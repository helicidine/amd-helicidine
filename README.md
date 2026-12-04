# Amd-Helicidine

An AMD Radeon-focused repo for the Xbox Series compatibility layer, tuned for stable frame pacing and a one-click launcher.

This repository and its releases contain no game content. You supply the files yourself.

## Performance

Measured on one PC: Ryzen 5 5600, Radeon RX 7800 XT 16 GB, 32 GB RAM, 1440p monitor. Launcher settings: Series S profile, Quality Auto (High), Locked 30, FSR 4 with frame generation. About 15 minutes of play.

Frames per second shown on screen, with frame generation on (one generated frame for each frame the game renders). The number of objects drawn per frame is what costs the most: this build is limited by the CPU.

| Objects drawn per frame | Average FPS shown |
|---|---|
| under 1,000 | 56 |
| 1,000 to 3,000 | 44 |
| 3,000 to 5,000 | 37 |
| 5,000 to 7,000 | 32 |
| 7,000 to 10,000 | 27 |
| over 10,000 | 20 |

> **Important:** play a first session of about 30 minutes to build the pipelines: drive around the city and visit different areas. That first session runs below 10 FPS; the sessions after it no longer do.

The F3 overlay shows the number of objects drawn (draws). Results depend on the CPU first: expect more with a faster one.

## Run

1. Download the latest `amd-helicidine-<version>.zip` from the [Releases](https://github.com/pablodevaccount/amd-helicidine/releases/latest) page.
2. Extract it into a folder of its own.
3. Double-click `VIctory Launcher.cmd`.
4. Pick your own copy of the game with **Game folder**, click **Warm Shaders** once, then **PLAY**.

The **Updates** button in the launcher tells you when a newer release is out.

## Run For Nerds

Build (Windows, Rust toolchain from `rust-toolchain.toml`):

```bat
set RUSTFLAGS=-C target-cpu=x86-64-v3
cargo build --release --locked -p victory
```

Put `target\release\victory.exe` in a folder together with `release\VIctory Launcher.cmd`, `release\VIctory.ps1`, the Agility SDK runtime in `D3D12\` (`D3D12Core.dll`) and AMD's FidelityFX DLLs in `fidelityfx\`. Then start:

```bat
"VIctory Launcher.cmd"
```

Pick your own copy of the game with **Game folder**, click **Warm Shaders** once, then **PLAY**.

## What this fork adds

Built on eikkapine/victory-amd v2026.11.30.8. Every change below has its own switch: the name in the table with the usual prefix, for example `VICTORY_PERF_VIEW_CACHE` for `VIEW_CACHE`. All are on by default; `VICTORY_PERF_VIEW_CACHE=0` in **Advanced switches** brings that part's original behaviour back.

| Area | Switches | What it does |
|---|---|---|
| Texture views | `VIEW_CACHE` | Each translation thread keeps the texture views it made and copies them instead of making them again. Measured in one session, switching it on and off every 30 s: +0.6 to +1.5 rendered FPS |
| Memory guards | `WRITES_SHARED` | The emulator's own writes into game memory (streaming notices, copies back) open guarded blocks under the shared lock, as the game's own faults do. Before, they took the lock exclusively 92 to 98 times a frame; now 0 |
| Memory guards | `GUARD_SLICE`, `GUARD_RUN_MOST`, `KERNEL_DONE` | Shorter holds of the guards' lock: it is let go between runs of blocks and every 16 blocks, and the end of a file read no longer waits for it |
| Locks | `STAGING_SHARDS`, `STAGING_MAKE`, `STAGING_FREE`, `LOOSE_FOUND`, `LOOSE_LOOK`, `WC_CACHE`, `UPLOAD_SEEN` | Sharded texture staging table, lookups without the shared lock, and memory released outside the locks |
| Background sweeps | `SWEEP_SLICE`, `SWEEP_SLICE_RES`, `SWEEP_BOOST` | The sweeps let go of their tables in slices and run at normal priority while they hold one, so the threads waiting behind them are not kept waiting |
| Work order | `BIG_FIRST`, `RELAY_GIVE_UP` | The longest refreshes of a batch are handed out first; the relay stops waiting for a landing that cannot come |
| Textures | `TEX_PAGES`, `TEX_BACKOFF`, `READBACK_POOL` | Only written pages are hashed, quiet textures are checked less often (every 8 up to every 64 frames), readback buffers are reused |
| Pipelines | `ROOT_DEDUPE` | Identical root signatures share one object (386 made for 4,096 asked). The wait for a pipeline that is not built yet is 50 ms a frame instead of 500 (`VICTORY_PIPELINE_WAIT_MS=500` restores it) |
| Video memory | `RESIDENCY_PRIO` | Render targets are the last thing Windows moves out of video memory when it is short |
| Logs and testing | `LOG_ASYNC`, `AB` | Log lines are written on their own thread; `VICTORY_AB=<seconds>,<switch>` alternates a switch during one session for A/B measurements |
| Launcher | `LAUNCH_DEFAULTS` | Tuned launcher values (textures kept at 75 % of the budget, kept lists and scratch memory, texture pass capped at 8 ms). Measured on the PC above in two 20-minute sessions: +8 to 15 % FPS at equal load, frames over 250 ms nearly gone at 3,000 to 7,000 objects, video memory kept over 2 GB under budget |

## Launcher options

| Option | Choices | Notes |
|---|---|---|
| Quality | Auto, High, Medium, Low | Auto: High with 16 GB of VRAM or more, Medium with 12 GB, Low below |
| Resolution | Auto, 1080p, 1440p, 4K | Auto: the console profile's own size |
| Console profile | Auto, Series S, Series X (heavier) | Auto picks Series S: steadier frame rate, less memory |
| Frame rate | Locked 30, Uncapped (unstable) | |
| Upscaler | Auto, FSR 4, FSR 3, Off | Needed for frame generation |
| Upscale quality | Performance, Balanced, Quality | Series X only |
| Frame generation | Off, Auto, FSR 3 FG, FSR 4 FG | Doubles the frames shown, not the game's speed |
| Ray tracing | Off, Software | Software costs performance |
| Window | Borderless, Windowed | |
| Ultrawide | Off, On | Uses the free VI-Ultrawide mod, downloaded once |
| F3 overlay at start | Off, On | F3 toggles it in game either way |
| Mouse and keyboard | On, Off | |
| Performance mode | Off, On | Less video memory and RAM (textures capped at 512 px) |
| Compile shaders first | On, Off | Compiles known shaders before each start |
| Skip intro movie | checkbox | Startup videos only |
| Advanced switches | `NAME=value` pairs separated by `;` | For testing. Every optimization of this fork is on by default; `VICTORY_PERF_VIEW_CACHE=0`, for example, turns one off |

| Button | What it does |
|---|---|
| PLAY | Starts the game with the settings above |
| Warm Shaders | Builds the shader cache ahead of time (once, and after updates) |
| Fix Shaders | Moves the shader cache aside so it is rebuilt; run Warm Shaders next |
| Import Save | Imports a save from a zip |
| Logs | Opens the `logs` folder (one run log, frame-time file and settings file per launch) |
| Updates | Checks this repository's releases for a newer version |

Settings are saved to `victory.ini` next to the launcher.

## Credits

Built on [Marvisak/VIctory](https://github.com/Marvisak/VIctory) and the community forks eikkapine/victory-amd, [RAZDA4A-XEN](https://github.com/crossducking/RAZDA4A-XEN), hazza, LibsMQG/hle-d3d12-amd, VIctory-RX7600 and OP-lite.

## License

GPL-3.0, see [LICENSE](LICENSE). Third-party components keep their own licenses (see [third_party](third_party)). Not affiliated with or endorsed by Microsoft or AMD.
