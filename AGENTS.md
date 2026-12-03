# wdisplays Rust port

This is a work-in-progress GTK 3 port of wdisplays. `src/compositor.rs` reads output state directly via `zwlr_output_manager_v1` and handles native configuration transactions. GDK discovery is an approximate, read-only fallback. Exercise layout changes in demo mode or an isolated compositor rather than applying test changes to a user's desktop.

## Development

- `.github/workflows/packages.yml` packages a locked release build for x86-64. Pushes and PRs produce a workflow artifact; publishing a release attaches `.deb`, `.rpm` and `SHA256SUMS`. To backfill an existing release, dispatch the workflow from `main` with its exact `vX.Y.Z` tag. The packaging recipes come from the workflow ref; the application and license come from the tag.

- Physical monitor identification uses GTK 3's `libgtk-layer-shell.so.0` runtime and the compositor's layer-shell protocol. Use the same GDK monitor for the connector label and layer surface placement.

- Rust 1.92+ and `pkg-config` with GTK 3 development libraries (including GLib, Pango and Cairo). Wayland crates handle protocol bindings; `gl` and `glutin` support the planned OpenGL renderer.
- Build: `cargo build --locked` with a local `Cargo.lock`, or `cargo build` if starting from a fresh checkout (the lockfile is ignored).
- Run from a desktop terminal: `GDK_BACKEND=wayland ./target/debug/wdisplays`. Use `WDISPLAYS_DEMO=1` for simulated outputs. A non-desktop shell may need the Wayland session environment from `systemctl --user show-environment`.
- Test: `cargo test`. Lint: `cargo clippy --all-targets`. Format Rust edits with `rustfmt` or `cargo fmt`.

## Architecture and conventions

- Show Screen Contents uses `ext-image-copy-capture-v1` and `ext-output-image-capture-source-manager-v1` directly. Each active connector has one session and reusable anonymous SHM buffer. Consume pixels only after `ready`. Focus loss stops requests and freezes thumbnails; switching capture off clears them. No capture helper or screenshot files are involved.

- The binary calls `wdisplays::run` in `src/application.rs`; share the library modules rather than compiling a second copy from `main.rs`. Check warnings with `cargo clippy --locked --all-targets -- -D warnings`.

- Watch native output-manager `done` batches on the GTK loop. A WM restore may update live scale while the window stays open. Refresh clean forms; keep staged edits against the new live baseline when connector membership is unchanged.

- Each Apply uses a fresh Wayland serial. Merge fields edited since the form baseline with the current compositor state; comparing entire snapshots for equality can indefinitely reject a second Apply after River settles a layout.

- Changing the all-monitor DPI field stages scale and reflowed positions as one batch. Optional Apply immediately debounces actual edits for one second (after release for dragging); preview redraws do not restart that timer. Manual and automatic applies both use the same 15-second Keep/Revert trial.

- `src/main.rs` initializes GTK and discovers displays. `src/state.rs` owns shared display and widget state; `src/ui/` builds forms, handles signals, and draws the layout preview.
- GTK signals run synchronously. Take a snapshot from `WdState` and release its mutex before mutating widgets whose handlers also lock state. Setting the mode form's spin buttons under that lock previously hung startup.
