# Developer Editor

## Development commands

```sh
cargo xtask check          # Check formatting, run Clippy, and test the entire workspace
cargo run                  # Launch the editor
cargo xtask build --debug  # Build in debug mode
cargo xtask build          # Build in release mode
cargo xtask version        # Print the workspace version
```

Cargo writes the `developer-editor` binary to `target/debug` or `target/release`. To build for another platform, specify `--target T` and install the corresponding compiler and linker.

The `cargo xtask check windows` command checks the code for the x86_64 MSVC target. Running it outside Windows requires cargo-xwin.

Packaging, signing, and publishing are not yet implemented.

## Project structure

- `crates/app` builds the editor’s single executable and handles startup and configuration.
- `crates/ui` manages the eframe window with the Glow renderer, localization, menus, and side panels. Built-in eframe persistence is disabled.
- `crates/project` tracks projects, open files, and project history.
- `crates/editor` manages tabs, text buffers, and line numbers.
- `crates/ui/src/tabs.rs` renders tabs for both the editor and the bottom panel. Only file tabs have a close button and change indicators.
- `crates/bottom-panel` provides the bottom panel with Log, Terminal, and Ports tabs.
- `xtask` is a standalone development tool. Its Cargo alias is defined in `.cargo/config.toml`.
- `crates/ui/src/platform.rs` styles the egui panels for each operating system. The OS manages the window frame. By default, the editor follows the system theme and falls back to egui’s built-in fonts when system fonts are unavailable.
- `crates/app/src/config.rs` reads TOML files and writes them atomically. On first launch, the editor creates `~/.de/config.toml`, `~/.de/theme.toml`, and `~/.de/recent.toml`. On Windows, the directory is in the user profile.
- `crates/app/src/instance.rs` receives the `show` command over a local socket. Launching the editor again brings the first window back into focus.
