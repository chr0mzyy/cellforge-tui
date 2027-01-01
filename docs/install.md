# Use CellForge in another project

Start from an existing Rust 2024 application using Rust 1.101 or newer. From a sibling checkout use

```sh
cargo add --path ../cellforge-tui/crates/cellforge-core
cargo add --path ../cellforge-tui/crates/cellforge-ui
```

Copy [summary.rs](../crates/cellforge-cli/examples/summary.rs) into src/main.rs of a new application and run `cargo run`. The example converts a job count into a status line for a CI log. For an interactive application add cellforge-terminal the same way and try [counter.rs](../crates/cellforge-cli/examples/counter.rs).

To install directly from GitHub use

```sh
cargo install --locked --git https://github.com/chr0mzyy/cellforge-tui.git cellforge-cli
cellforge-cli demo
```

## Registry installation

For the 0.1.2 release, once indexed, use the commands below. Add only the modules your app needs.

```sh
cargo add cellforge-core@0.1.2 cellforge-ui@0.1.2
cargo add cellforge-terminal@0.1.2 cellforge-themes@0.1.2 cellforge-fx@0.1.2
cargo add cellforge-ratatui@0.1.2 --features bridge
cargo install --locked cellforge-cli --version 0.1.2
```

## Maintainers

All seven manifests inherit the workspace version, MIT license, repository and MSRV. For a registry rehearsal run `cargo package --workspace --locked` followed by `cargo publish --workspace --dry-run --locked`. The workspace simulation resolves unpublished sibling packages together. Build the documentation with `cargo doc --workspace --all-features --no-deps`. docs.rs enables all features including the optional bridge.

Publish core first, then terminal, ui, fx, themes and ratatui in any order, then cli. Confirm each dependency is indexed before dependent packages. Obtain owner approval for the exact revision and versions before upload. Version 0.1.1 was the first registry release.

The Release artifacts workflow tests native builds on five runner configurations. It runs on relevant pull requests and manual dispatch. Download release-review, inspect RELEASE.md and verify SHA256SUMS from the extracted directory. Review third-party notices and obtain approval before distributing binaries. Public release creation is a separate owner decision.
