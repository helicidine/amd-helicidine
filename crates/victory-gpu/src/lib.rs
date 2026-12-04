//! D3D12.X on host D3D12.

#[cfg(all(test, windows))]
mod agility;
#[cfg(windows)]
mod ambient;
#[cfg(all(windows, feature = "diagnostics"))]
mod book;
#[cfg(all(windows, feature = "diagnostics"))]
mod capture;
#[cfg(windows)]
mod census;
#[cfg(windows)]
mod compose;
pub mod console;
#[cfg(all(windows, feature = "diagnostics"))]
mod copystat;
#[cfg(windows)]
mod cores;
pub mod descriptor;
pub mod device;
#[cfg(windows)]
mod draw;
pub mod dxgi;
#[cfg(windows)]
pub mod external;
#[cfg(all(windows, feature = "diagnostics"))]
mod faultbook;
pub mod fence;
pub mod frame;
#[cfg(windows)]
mod framegen;
#[cfg(windows)]
mod host;
#[cfg(windows)]
mod indirect;
#[cfg(windows)]
mod inplace;
#[cfg(windows)]
mod land;
#[cfg(windows)]
mod lightprobe;
pub mod list;
#[cfg(windows)]
mod memory;
pub mod object;
#[cfg(windows)]
pub(crate) mod phase2_prof;
#[cfg(windows)]
mod picked;
pub mod pipeline;
#[cfg(windows)]
mod pool;
#[cfg(all(windows, feature = "diagnostics"))]
mod popwatch;
#[cfg(windows)]
mod port;
#[cfg(windows)]
mod port_cbv;
#[cfg(windows)]
pub mod port_descriptors;
#[cfg(windows)]
mod port_journal;
#[cfg(windows)]
mod primitive;
pub mod query;
pub mod queue;
#[cfg(all(windows, feature = "diagnostics"))]
pub mod replay;
#[cfg(windows)]
mod residency;
pub mod resource;
pub mod root;
#[cfg(windows)]
mod safecopy;
#[cfg(windows)]
mod sampler;
#[cfg(windows)]
pub mod shader_cache;
#[cfg(windows)]
mod shadow;
pub mod signature;
mod switch;
mod tally;
#[cfg(windows)]
mod texlate;
#[cfg(windows)]
mod texstore;
#[cfg(windows)]
mod tiles;
mod wc;
#[cfg(windows)]
mod ab;
#[cfg(windows)]
mod tdr;
#[cfg(windows)]
mod texback;
#[cfg(windows)]
mod texture;
pub mod timeline;
#[cfg(windows)]
pub mod titlewrite;
#[cfg(windows)]
mod upload;
#[cfg(windows)]
mod watch;

#[cfg(windows)]
pub use host::{on_failure, world_entered};
#[cfg(windows)]
pub use memory::prepare_inputs;

/// Whether `switch` is on now, if it is one of those `VICTORY_AB` turns on and off while the title
/// runs (`ab`).
#[cfg(all(windows, feature = "diagnostics"))]
pub fn switched(switch: &str) -> Option<bool> {
    ab::pick(switch)
}

/// What the frame is at (`copystat::phase`), for the sampling profiler.
#[cfg(all(windows, feature = "diagnostics"))]
pub fn frame_phase() -> u32 {
    copystat::phase()
}

/// Frames the title has begun (its frame waits that ended), for logs.
pub fn frames_begun() -> u64 {
    frame::current()
}
#[cfg(windows)]
pub use inplace::{
    title_memory_freeing, title_memory_section, title_memory_section_gone, title_memory_view,
};
#[cfg(windows)]
pub use watch::{
    kernel_writing, title_memory_allocated, title_memory_freed, title_memory_reading,
    title_memory_remapped, title_memory_remapping, title_memory_splitting, title_memory_unmapping,
    title_memory_written, writing as kernel_will_write, writing_with_aliases as kernel_wrote_plain,
};
pub use wc::title_memory_protection;
