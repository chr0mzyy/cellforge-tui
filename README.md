# CellForge TUI

CellForge is a modular Rust framework for terminal interfaces with a cell-based renderer, composable widgets, time-based animation and optional export to Ratatui.

![CellForge Showcase switching between live frame timings, widgets, animation, themes, CPU benchmarks and keyboard help](assets/showcase.gif)

[Terminal recording](assets/showcase.cast) · [Programming guide](docs/guide.md) · [Examples](crates/cellforge-cli/examples)

## Features

- Draw into a double buffer and send only changed runs to the terminal.
- Lay out 14 widgets with fixed, minimum and proportional constraints.
- Edit grapheme clusters, navigate controls by keyboard and handle pointer input.
- Animate colors, gradients, progress and text with an optional reduced-motion mode.
- Choose one of five built-in palettes or load a TOML file.
- Test rendering without a terminal using a recording backend.

## Built with CellForge

[CellForge Monitor](examples/system-monitor) turns system samples into a read-only dashboard. Filter processes, inspect a PID or switch network interfaces. The layout fits terminals down to 40 × 12.

![Filter simulated processes and inspect rust-analyzer in CellForge Monitor](examples/system-monitor/tasks.gif)

From a checkout, install the standalone monitor and try the same demo. Omit `--demo` for live data.

```sh
cargo install --locked --path examples/system-monitor
cellforge-monitor --demo
```

**Build your own terminal app.** Start with the [counter](crates/cellforge-cli/examples/counter.rs), replace its number with a build status or queue length, then use the [Monitor event loop](examples/system-monitor/src/input.rs) to refresh on a timer. We welcome small, runnable [example contributions](CONTRIBUTING.md) that show what you built.

## When to use CellForge

Use the core alone for headless rendering, or add widgets and an event loop independently. If your application already uses Ratatui, the [bridge example](crates/cellforge-ratatui/examples/bridge.rs) draws into a CellForge buffer and adds a Ratatui paragraph after export. Conversion allocates a new buffer. Choose a single owner for terminal I/O.

## Quick start

Use Rust 1.101 or newer, edition 2024, and a native linker.

### Try the released demo

For the latest [registry build](https://crates.io/crates/cellforge-cli), run

```sh
cargo install --locked cellforge-cli
cellforge-cli demo
```

Use 40 × 12 or larger with 0.1.2. Older builds require 56 × 18. Press Q to quit outside the editor.

### Explore the development checkout

To try the interactive demo and the latest examples on `main`, run

```sh
git clone https://github.com/chr0mzyy/cellforge-tui.git
cd cellforge-tui
cargo run --locked -p cellforge-cli -- demo
```

For a smaller example or a local installation, run

```sh
cargo install --locked --path crates/cellforge-cli
cellforge-cli demo
cargo run --locked -p cellforge-cli --example summary
cargo run --locked -p cellforge-cli --example counter
cargo run --locked -p cellforge-cli --example stopwatch
cargo run --locked -p cellforge-cli --example count
cargo run --locked -p cellforge-cli --example ruler
```

The [counter](crates/cellforge-cli/examples/counter.rs) redraws on Enter and exits on q.

The [stopwatch](crates/cellforge-cli/examples/stopwatch.rs) measures elapsed time using a monotonic clock. Space pauses or resumes, r resets, and q quits. Pausing stops ticks and excludes idle time.

The headless [count](crates/cellforge-cli/examples/count.rs) example shows how a custom backend measures changed runs and submitted columns. The [Unicode ruler](crates/cellforge-cli/examples/ruler.rs) compares CellForge's reported widths with terminal alignment. To use the released core, run `cargo add cellforge-core@0.1`. To use the development core from a sibling Cargo project, add this entry under its dependencies.

```toml
cellforge-core = { path = "../cellforge-tui/crates/cellforge-core" }
```

See [integration and registry instructions](docs/install.md) for cargo add, cargo install and external project examples.

## Minimal example

This program writes a line into a buffer and prints a plain-text snapshot. It needs no terminal session.

```rust
use cellforge_core::{Buffer, Color, Size, Style};

fn main() {
    let mut buffer = Buffer::new(Size(24, 1));
    let ink = Style::new(Color(220, 240, 255), Color(16, 19, 25));
    buffer.write(buffer.area(), "Hello, CellForge!", ink);
    println!("{}", buffer.snapshot());
}
```

## Showcase

```sh
cargo run -p cellforge-cli -- demo
cargo run --release -p cellforge-cli -- demo --rgb --fps 60
cargo run -p cellforge-cli -- demo --ascii --reduced-motion --theme crates/cellforge-cli/themes/Custom.toml
```

The 0.1.2 demo fits in 40 × 12 cells. Below 56 columns or 18 rows, the header shows the current page above six numbered tabs. Press 1–6 or click a tab. Tab and Shift+Tab move focus in Widgets. Enter activates a control. Esc leaves the editor or closes a dialog. Q quits outside the editor. Ctrl+C exits anywhere.

| Page | What to try |
| --- | --- |
| Overview | Watch frame time, presentation rate and submitted cell counts. |
| Widgets | Toggle the dialog button, edit a name and select rows with the arrows. |
| Effects | Adjust the speed with Up/Down and toggle motion with Enter. |
| Themes | Preview palettes with Up/Down or click a swatch. |
| Benchmark | Press Enter for an in-memory CPU sample. |
| Help | Review keyboard and mouse controls. |

## Architecture

The application owns state. Widgets borrow it for a frame. The runtime schedules redraws after changes and during animation.

| Crate | Responsibility |
| --- | --- |
| [core](crates/cellforge-core) | Geometry, cells, opaque layers, diffing and headless tests |
| [terminal](crates/cellforge-terminal) | Crossterm session, batched output and application loop |
| [ui](crates/cellforge-ui) | Layout, controls, focus and widgets |
| [fx](crates/cellforge-fx) | Time sampling, easing and color interpolation |
| [themes](crates/cellforge-themes) | Strict TOML palettes |
| [ratatui](crates/cellforge-ratatui) | Optional one-way buffer and style conversion |
| [cli](crates/cellforge-cli) | Interactive demo and CPU profiling |

See [design decisions](ARCHITECTURE.md) and [measurement methodology](benchmarks/README.md).

## Current limitations

- Each scheduled draw compares the full grid. The 30, 60 and 120 FPS settings cap submissions. Actual refresh depends on the emulator.
- Unicode width can differ by font and emulator. Use --ascii for simpler decorations. NO_COLOR suppresses Crossterm colors even with --rgb.
- The adapter targets Ratatui 0.30.2 and exports RGB, bold, italic and underline. It does not import widgets or share an event loop.
- Theme files are read at startup. The CLI accepts up to 64 KiB.
- Interactive tests run in a Linux pseudoterminal. Native macOS and Windows sessions remain unverified.

## Contributing

Start with the [contribution guide](CONTRIBUTING.md) and [task proposals](COMMUNITY_TASKS.md). Read the [code of conduct](CODE_OF_CONDUCT.md) and [security policy](SECURITY.md). See the [roadmap](ROADMAP.md) and [changelog](CHANGELOG.md) for scope.

## License

[MIT](LICENSE)
