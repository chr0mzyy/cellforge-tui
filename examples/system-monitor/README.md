# CellForge Monitor

A read-only system monitor built with the public CellForge crates. The standalone workspace keeps system probes and the optional NVIDIA driver binding out of the framework.

![CellForge Monitor in a 120-column terminal with simulated data, process filtering and theme switching](monitor.gif)

The recording is a real terminal session using **DEMO** mode. Its repeatable fixture never initializes live probes. Live mode shows local process names, mounts and host information. Use demo mode for screen sharing.

## Install from source

The monitor lives in this checkout as a separate application. From the repository root, run

```sh
cd examples/system-monitor
cargo install --locked --path .
cellforge-monitor --demo
```

![Installing from the example directory and launching demo mode with a warm Cargo cache](install.gif)

Run `cellforge-monitor` for live data. The clip uses cached build dependencies. A first build may take longer.

## Run without installing

With Rust 1.101 or newer, from this directory run

```sh
cargo run --locked --release -- --demo
cargo run --locked --release
cargo run --locked --release --features gpu
cargo run --locked --release -- --ascii --reduced-motion
```

The installed binary uses the features selected at installation. Add `--features gpu` to the install command for GPU support.

## Controls

| Key | Action |
| --- | --- |
| 1 through 6 | CPU, memory, processes, disks, network, system |
| Tab / Shift+Tab | Next / previous panel |
| Down / Up or j / k | Move through processes, logical CPUs, mounts or interfaces |
| / | Filter by name or PID. Exact PID matches come first. Type freely, including q and spaces |
| Enter | Accept a filter, then open the selected process |
| Esc | Cancel search, dismiss details or clear the filter |
| s / r | Cycle CPU, resident memory, name and PID sorting / reverse order |
| t / Space | Cycle the five palettes / pause or resume sampling |
| ? | Show shortcuts |
| q / Ctrl+C | Quit outside search / quit at any time |

At 120 × 40 and larger all six panels are visible. At 80 × 24 two panels share the screen. Smaller terminals show one panel down to 40 × 12. Below that size the app requests a resize.

Try `3`, type `/rus`, then press Enter twice to inspect a matching process. Esc returns to the list.

![Process search and details in demo mode](tasks.gif)

## Reading the numbers

- CPU usage requires two samples. Process CPU can exceed 100% across cores. Frequency, when available, refers to the first logical CPU.
- Memory and disk figures use powers of 1024. K, M and G stand for KiB, MiB and GiB. Free RAM is the OS estimate of available memory.
- Network totals are interface counters. Rates use elapsed time between samples, including time spent paused. Counter resets clear the chart. Each sparkline scales independently to the visible peak.
- System time is UTC in live mode. OS support and permissions affect process visibility, mounts, CPU frequency and swap reporting. Some platforms expose zero for unavailable counters. Remote mounts can slow synchronous refreshes.
- The optional NVML probe queries device zero. It requires compatible NVIDIA drivers and access to utilization, memory and temperature. Missing readings leave the GPU panel unavailable.
- Linux x86_64 was exercised in a PTY. Native interactive behavior elsewhere and physical NVIDIA readings still need verification.

## Implementation and tests

`metrics.rs` collects snapshots with sysinfo. `fixture.rs` supplies deterministic demo snapshots. `main.rs` owns configuration, selection and sorting. `history.rs` retains at most 160 samples per series. `input.rs` handles CellForge events and separates roughly one-second sampling from a 220 ms CPU bar transition. Pausing disables ticks. Reduced motion skips transitions.

`layout.rs` partitions the viewport into disjoint rectangles. `view.rs` draws Panel, Sparkline and ProgressBar widgets into a Frame. CellForge handles differential output and terminal restoration. ASCII mode changes chart and border glyphs while preserving Unicode names.

```sh
cargo test --locked
cargo test --locked --all-features
cargo test --locked --release differential_frames -- --nocapture
cargo build --locked --release --all-features
python3 session.py target/release/cellforge-monitor
```

On Linux, the test suite also checks RAM against /proc/meminfo and follows a short-lived child process through search, selection and exit. It sends one local UDP datagram to itself to verify interface counters. These checks require procfs, loopback and the cat utility. The last command needs Linux, Python 3.11+ and a default Cargo target directory. The timing test measures drawing and presentation to a Recorder for 500 changing 120 × 40 frames after one warm-up frame. It excludes sampling, sorting, terminal I/O and emulator costs.
