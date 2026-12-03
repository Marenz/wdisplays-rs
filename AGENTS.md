# wdisplays Rust port

This is a work-in-progress GTK 3 port of wdisplays. `src/compositor.rs` reads the compositor's connector, physical mode, transform and fractional scale directly via `zwlr_output_manager_v1` at startup. GDK is an approximate fallback if the protocol is unavailable. Applying changes through the compositor is not yet implemented.

## Development

- Physical monitor identification uses GTK 3's `libgtk-layer-shell.so.0` runtime and the compositor's layer-shell protocol. Use the same GDK monitor for the connector label and layer surface placement.

- Rust 1.92+ and `pkg-config` with GTK 3 development libraries (including GLib, Pango and Cairo). Wayland crates handle protocol bindings; `gl` and `glutin` support the planned OpenGL renderer.
- Build: `cargo build --locked` with a local `Cargo.lock`, or `cargo build` if starting from a fresh checkout (the lockfile is ignored).
- Run from a desktop terminal: `GDK_BACKEND=wayland ./target/debug/wdisplays`. Use `WDISPLAYS_DEMO=1` for simulated outputs. A non-desktop shell may need the Wayland session environment from `systemctl --user show-environment`.
- Test: `cargo test`. Lint: `cargo clippy --all-targets`. Format Rust edits with `rustfmt` or `cargo fmt`.

## Architecture and conventions

- `src/main.rs` initializes GTK and discovers displays. `src/state.rs` owns shared display and widget state; `src/ui/` builds forms, handles signals, and draws the layout preview.
- GTK signals run synchronously. Take a snapshot from `WdState` and release its mutex before mutating widgets whose handlers also lock state. Setting the mode form's spin buttons under that lock previously hung startup.
