# Changelog

## 0.1.2 — Compact Showcase and Unicode Examples

### Showcase and keyboard navigation

All six pages fit a 40 × 12 terminal. Number keys and clickable tabs select pages. The compact editor keeps its own shortcuts while focused. Smaller windows show a resize prompt. Thanks to @lightning123-u for #14.

### Unicode and rendering examples

- @Hiue259 documented wide glyph clipping and added a tested example of clearing a continuation column in #8.
- @DushsK added a counting backend for initial, unchanged and sparse frames in #11 and a Unicode ruler with a snapshot test in #12. Try `cargo run -p cellforge-cli --example ruler` from the checkout.

### Documentation and regression coverage

- @devkappiushon explained indexed colors and tested quantization boundaries in #9, then traced focus through the Widgets editor in #10.
- Installation instructions cover the registry and local builds. Completed proposals have been removed from the community task list.
- The CLI reports its version with `--version`. Archive checks validate the extracted version. Tests cover resizing, page navigation and terminal restoration.

## 0.1.1

- Bundle themes, examples, benchmarks and tests with their respective Cargo packages.
- Add a headless job summary example and integration instructions.
- Prepare native CLI archives with checksums and third-party notices.
- Read the Showcase version from the package manifest.

## 0.1.0

First source distribution of CellForge TUI.

- Draw styled graphemes into double-buffered grids with clipped opaque layers and differential output.
- Build keyboard and mouse applications with Crossterm, 14 widgets and a state-driven runtime.
- Sample animations by elapsed time and load RGB palettes from TOML.
- Export cells and basic styles to Ratatui 0.30.2 with the optional bridge feature.
- Explore six interactive pages, three Rust examples and reproducible CPU workloads.

This version is intended for use from a checkout. The public API may change before 1.0. Native macOS and Windows terminal behavior still needs validation.
