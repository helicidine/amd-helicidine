//! One tracing setup for every binary.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{SendError, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use tracing::{Level, Metadata};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// The most verbose level this build can log.
const CAP: LevelFilter = if cfg!(feature = "diagnostics") {
    LevelFilter::TRACE
} else {
    LevelFilter::INFO
};

#[derive(Clone)]
struct TeeMakeWriter {
    file: Arc<Mutex<File>>,
}

struct TeeWriter {
    stderr: io::Stderr,
    file: Arc<Mutex<File>>,
}

impl<'a> MakeWriter<'a> for TeeMakeWriter {
    type Writer = TeeWriter;

    fn make_writer(&'a self) -> Self::Writer {
        TeeWriter {
            stderr: io::stderr(),
            file: Arc::clone(&self.file),
        }
    }
}

impl Write for TeeWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let _ = self.stderr.write_all(buf);
        if let Ok(mut f) = self.file.lock() {
            let _ = f.write_all(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        let _ = self.stderr.flush();
        if let Ok(mut f) = self.file.lock() {
            let _ = f.flush();
        }
        Ok(())
    }
}

/// Lines waiting for the writer thread; with more than this many waiting, new ones are dropped
/// instead of stalling the thread that logs.
const QUEUE_LINES: usize = 16_384;

/// Lines dropped since the writer last said so.
static DROPPED: AtomicU64 = AtomicU64::new(0);

/// The writer thread's name, so that it never waits for itself.
const WRITER_THREAD: &str = "victory-log";

/// How long a line that must be out before the caller goes on is waited for at most.
const WAIT_AT_MOST: Duration = Duration::from_secs(2);

/// The writer thread's queue, once [`init`] made one.
static QUEUE: OnceLock<SyncSender<Queued>> = OnceLock::new();

/// The writer thread [`init`] started, so that the process exit can spare it
/// ([`writer_thread_handle`]).
static WRITER: OnceLock<std::thread::JoinHandle<()>> = OnceLock::new();

/// A panic happened: from then on every line is waited for, as the process may end at any moment.
static PANICKED: AtomicBool = AtomicBool::new(false);

/// What the writer thread is given.
enum Queued {
    /// A line, written in its turn.
    Line(Vec<u8>),
    /// A line, written in its turn and flushed; then `done` is told, so that the caller knows
    /// everything before it is out.
    Wait(Vec<u8>, SyncSender<()>),
}

/// Log lines handed to one writer thread (`VICTORY_PERF_LOG_ASYNC`, on unless `0`; `0`:
/// [`TeeMakeWriter`] or stderr, written on the thread that logs, as before).
#[derive(Clone)]
struct QueuedMakeWriter {
    send: SyncSender<Queued>,
}

struct QueuedWriter {
    send: SyncSender<Queued>,
    line: Vec<u8>,
    /// Written before the caller goes on.
    wait: bool,
}

impl<'a> MakeWriter<'a> for QueuedMakeWriter {
    type Writer = QueuedWriter;

    fn make_writer(&'a self) -> Self::Writer {
        QueuedWriter {
            send: self.send.clone(),
            line: Vec::new(),
            wait: PANICKED.load(Relaxed),
        }
    }

    fn make_writer_for(&'a self, meta: &Metadata<'_>) -> Self::Writer {
        QueuedWriter {
            send: self.send.clone(),
            line: Vec::new(),
            wait: *meta.level() == Level::ERROR || PANICKED.load(Relaxed),
        }
    }
}

impl Write for QueuedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.line.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for QueuedWriter {
    // One event is one writer: its line goes as one message.
    fn drop(&mut self) {
        if self.line.is_empty() {
            return;
        }
        let line = std::mem::take(&mut self.line);
        if self.wait {
            write_and_wait(&self.send, line);
            return;
        }
        match self.send.try_send(Queued::Line(line)) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) => {
                DROPPED.fetch_add(1, Relaxed);
            }
            Err(TrySendError::Disconnected(Queued::Line(line) | Queued::Wait(line, _))) => {
                let _ = io::stderr().write_all(&line);
            }
        }
    }
}

/// Queues `line` (never dropped: waits for room) and waits until the writer has written it and
/// everything queued before it.
fn write_and_wait(send: &SyncSender<Queued>, line: Vec<u8>) {
    if std::thread::current().name() == Some(WRITER_THREAD) {
        // (Not reached: the writer does not log. Kept from waiting for itself.)
        let _ = io::stderr().write_all(&line);
        return;
    }
    let (done, written) = sync_channel::<()>(1);
    match send.send(Queued::Wait(line, done)) {
        Ok(()) => {
            let _ = written.recv_timeout(WAIT_AT_MOST);
        }
        Err(SendError(Queued::Line(line) | Queued::Wait(line, _))) => {
            let _ = io::stderr().write_all(&line);
        }
    }
}

/// The sending side of a writer thread that writes what `inner` would have, in order.
fn queued_writer(
    mut inner: impl Write + Send + 'static,
) -> Option<(SyncSender<Queued>, std::thread::JoinHandle<()>)> {
    let (send, recv) = sync_channel::<Queued>(QUEUE_LINES);
    let thread = std::thread::Builder::new()
        .name(WRITER_THREAD.into())
        .spawn(move || {
            while let Ok(queued) = recv.recv() {
                let (line, done) = match queued {
                    Queued::Line(line) => (line, None),
                    Queued::Wait(line, done) => (line, Some(done)),
                };
                let _ = inner.write_all(&line);
                let dropped = DROPPED.swap(0, Relaxed);
                if dropped > 0 {
                    let _ = writeln!(
                        inner,
                        "(log: {dropped} lines dropped, the log writer fell behind)"
                    );
                }
                if let Some(done) = done {
                    let _ = inner.flush();
                    let _ = done.try_send(());
                }
            }
            let _ = inner.flush();
        })
        .ok()?;
    Some((send, thread))
}

/// The handle of the thread that writes the log lines (`VICTORY_PERF_LOG_ASYNC`), if [`init`]
/// started one.
#[cfg(windows)]
pub fn writer_thread_handle() -> Option<std::os::windows::io::RawHandle> {
    use std::os::windows::io::AsRawHandle;
    WRITER.get().map(|thread| thread.as_raw_handle())
}

/// Waits until the lines logged so far are written, for a way out of the process that does not wait
/// for the writer thread.
pub fn flush() {
    if let Some(send) = QUEUE.get() {
        write_and_wait(send, Vec::new());
    }
}

/// Calls [`flush`] when dropped: `main` holds one, so that the lines logged last are written before
/// the process ends.
pub struct FlushOnDrop;

impl Drop for FlushOnDrop {
    fn drop(&mut self) {
        flush();
    }
}

/// Whether lines go to a writer thread of their own (`VICTORY_PERF_LOG_ASYNC`, on unless `0`).
fn log_async() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_PERF_LOG_ASYNC").is_none_or(|v| v != "0"))
}

/// Before a panic is printed, the lines logged before it are written.
fn flush_at_panics() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        PANICKED.store(true, Relaxed);
        flush();
        before(info);
    }));
}

fn open_log_file(path: &Path) -> io::Result<File> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
}

pub fn init(default_level: &str) {
    let filter = std::env::var("VICTORY_LOG")
        .or_else(|_| std::env::var("RUST_LOG"))
        .ok()
        .and_then(|v| EnvFilter::try_new(v).ok())
        .unwrap_or_else(|| EnvFilter::new(default_level));

    let log_file = std::env::var_os("VICTORY_LOG_FILE")
        .filter(|v| !v.is_empty())
        .and_then(|p| open_log_file(Path::new(&p)).ok());

    let queued = if log_async() {
        match &log_file {
            Some(file) => file.try_clone().ok().and_then(|f| {
                queued_writer(TeeWriter {
                    stderr: io::stderr(),
                    file: Arc::new(Mutex::new(f)),
                })
            }),
            None => queued_writer(io::stderr()),
        }
    } else {
        None
    };
    if let Some((send, thread)) = queued {
        let make = QueuedMakeWriter { send: send.clone() };
        let installed = if log_file.is_some() {
            tracing_subscriber::registry()
                .with(CAP)
                .with(filter)
                .with(
                    tracing_subscriber::fmt::layer()
                        .with_target(true)
                        .with_ansi(false)
                        .with_writer(make),
                )
                .try_init()
        } else {
            tracing_subscriber::registry()
                .with(CAP)
                .with(filter)
                .with(
                    tracing_subscriber::fmt::layer()
                        .with_target(true)
                        .with_writer(make),
                )
                .try_init()
        };
        // (Only for the subscriber that is the one in use: a second `init`
        // changes nothing, as before.)
        if installed.is_ok() && QUEUE.set(send).is_ok() {
            let _ = WRITER.set(thread);
            flush_at_panics();
        }
        return;
    }

    if let Some(file) = log_file {
        let tee = TeeMakeWriter {
            file: Arc::new(Mutex::new(file)),
        };
        let _ = tracing_subscriber::registry()
            .with(CAP)
            .with(filter)
            .with(
                tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .with_ansi(false)
                    .with_writer(tee),
            )
            .try_init();
    } else {
        let _ = tracing_subscriber::registry()
            .with(CAP)
            .with(filter)
            .with(
                tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .with_writer(io::stderr),
            )
            .try_init();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sink the test reads back.
    struct Shared(Arc<Mutex<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn queued_writer_keeps_lines_whole_and_in_order() {
        let out = Arc::new(Mutex::new(Vec::new()));
        let (send, _writer) = queued_writer(Shared(out.clone())).unwrap();
        let make = QueuedMakeWriter { send: send.clone() };
        for i in 0..100 {
            let mut w = make.make_writer();
            write!(w, "line ").unwrap();
            writeln!(w, "{i}").unwrap();
        }
        write_and_wait(&send, b"last\n".to_vec());
        let text = String::from_utf8(out.lock().unwrap().clone()).unwrap();
        let want: String = (0..100)
            .map(|i| format!("line {i}\n"))
            .chain(["last\n".to_string()])
            .collect();
        assert_eq!(text, want);
    }

    #[test]
    fn waited_for_lines_are_out_when_the_writer_is_dropped() {
        let out = Arc::new(Mutex::new(Vec::new()));
        let (send, _writer) = queued_writer(Shared(out.clone())).unwrap();
        let make = QueuedMakeWriter { send };
        make.make_writer().write_all(b"before\n").unwrap();
        {
            let mut w = make.make_writer();
            w.wait = true;
            w.write_all(b"error\n").unwrap();
        }
        assert_eq!(out.lock().unwrap().as_slice(), b"before\nerror\n");
    }

    #[test]
    fn open_log_file_creates_parent_dirs_and_truncates() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("logs").join("run.log");

        {
            let mut f = open_log_file(&path).unwrap();
            f.write_all(b"first run\n").unwrap();
        }
        {
            let mut f = open_log_file(&path).unwrap();
            f.write_all(b"second run\n").unwrap();
        }

        let content = std::fs::read_to_string(&path).unwrap();
        assert_eq!(content, "second run\n");
    }

    #[test]
    fn tee_writer_mirrors_output_to_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tee.log");
        let file = open_log_file(&path).unwrap();
        let make = TeeMakeWriter {
            file: Arc::new(Mutex::new(file)),
        };

        let mut writer = make.make_writer();
        writer.write_all(b"hello log\n").unwrap();
        writer.flush().unwrap();

        let content = std::fs::read_to_string(&path).unwrap();
        assert_eq!(content, "hello log\n");
    }
}
