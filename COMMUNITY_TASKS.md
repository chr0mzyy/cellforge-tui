# Community tasks

These are proposals, not assigned issues. Search [open issues](https://github.com/chr0mzyy/cellforge-tui/issues) and [pull requests](https://github.com/chr0mzyy/cellforge-tui/pulls) before starting. Each row describes one reviewable change. Paths are relative to the repository root.

## Widgets and themes

| Problem | Expected result | Acceptance criteria | Suggested files | Difficulty |
|---|---|---|---|---|
| Long lists hide scroll position | Add a Scrollbar widget | Test empty data, height one and both endpoints | crates/cellforge-ui/src/lib.rs | Medium |
| Mutually exclusive choices require manual toggles | Add a RadioGroup widget | Arrow keys wrap, disabled choices are skipped and one choice remains active | crates/cellforge-ui/src/control.rs, crates/cellforge-ui/src/lib.rs | Medium |
| Numeric options require typing | Add a bounded Slider widget | Keyboard steps clamp to limits and zero range never panics | crates/cellforge-ui/src/lib.rs | Medium |
| No light palette ships in the built-in set | Add a high-contrast daytime palette | Validate all roles and show readable text on canvas and selection | crates/cellforge-cli/themes/Custom.toml, crates/cellforge-themes/src/lib.rs | Easy |
| Theme edits interrupt a running session | Add explicit reload | Reload on a keypress and preserve current colors after a malformed edit | crates/cellforge-cli/src/main.rs, docs/guide.md | Medium |
| Preview swatches lack names | Add a palette inspector | Show exact names and RGB values for all ten roles via keyboard | crates/cellforge-cli/src/view.rs | Easy |

## Examples and documentation

| Problem | Expected result | Acceptance criteria | Suggested files | Difficulty |
|---|---|---|---|---|
| No application demonstrates moving layers | Add a draggable panel example | Keyboard movement works too and uncovers content without trails | crates/cellforge-cli/examples/layers.rs, crates/cellforge-cli/Cargo.toml | Medium |
| Developers lack a real data example | Plot local numeric samples | Handle empty input, equal values and malformed rows with fixtures | crates/cellforge-cli/examples/series.rs, crates/cellforge-cli/Cargo.toml | Medium |

## Accessibility and Unicode

| Problem | Expected result | Acceptance criteria | Suggested files | Difficulty |
|---|---|---|---|---|
| Focus can disappear without colors | Add a noncolor focus marker | Identify every focused control in text-only snapshots | crates/cellforge-ui/src/lib.rs, crates/cellforge-cli/src/view.rs | Medium |
| Fast metrics are hard to inspect | Add a freeze shortcut | Keep readings stable until resumed and document the shortcut | crates/cellforge-cli/src/main.rs, crates/cellforge-cli/src/view.rs | Easy |
| Text selection currently requires external editing | Add grapheme-aware range selection | Shift+arrows and replacement preserve combining and ZWJ sequences | crates/cellforge-ui/src/control.rs, crates/cellforge-ui/src/lib.rs | Hard |
| Split writes of combining marks are easy to misuse | Document cluster boundaries | Add a tested comparison of complete and split grapheme writes | crates/cellforge-core/src/lib.rs, docs/guide.md | Easy |

## Platforms, testing and performance

| Problem | Expected result | Acceptance criteria | Suggested files | Difficulty |
|---|---|---|---|---|
| Windows console restoration lacks coverage | Add a ConPTY test | Verify cursor, input mode and resize on success and unwind | tests/windows_session.rs, .github/workflows/ci.yml | Hard |
| macOS display behavior remains unverified | Compare Terminal.app and iTerm2 | Record versions and results for keyboard, color and complex glyphs | docs/platforms.md, tests/session.py | Medium |
| Terminal multiplexers can hide RGB support | Document tmux fallback | Compare direct and nested sessions with automatic and explicit RGB | docs/guide.md | Easy |
| Example diffs cover few edit sequences | Add deterministic randomized replay tests | Rebuild a reference image from runs for 1,000 seeded edits and resizes | crates/cellforge-core/tests/grid.rs | Medium |
| Benchmarks exclude escape encoding | Measure serialized bytes and time | Compare contiguous and scattered changes at all four sizes | crates/cellforge-cli/benches/render.rs, crates/cellforge-terminal/src/lib.rs | Medium |
| Unchanged rows still require a scan | Prototype row invalidation | Match replayed full-frame output and report sparse and dense costs | crates/cellforge-core/src/lib.rs, crates/cellforge-cli/benches/render.rs | Hard |
| Edits near the end rescan long input | Cache grapheme boundaries during editing | Measure 10,000-character edits and test changes joining neighboring clusters | crates/cellforge-ui/src/control.rs, crates/cellforge-cli/benches/render.rs | Hard |
