# wdisplays-rs

Arrange Wayland monitors by dragging their live previews. Select a screen, try a fractional scale or rotation, and keep the result only if it looks right.

![Two labeled monitor tiles in the layout editor, with the selected monitor's settings alongside](docs/demo.png)

This is an independent Rust/GTK 3 port of **[wdisplays](https://github.com/artizirk/wdisplays)**. The original C application established the visual layout editor. This version pairs its familiar canvas and per-output controls with a centered auto-fit view, native Wayland capture, grouped scaling, and a timed confirmation workflow.

## Try a layout

1. **Identify the screens.** The connector name and color in each tile match its settings tab and the label shown on the physical monitor. Choose **☰ → Identify monitors** to show the labels again. The arrow points toward the panel’s bottom edge.
2. **Arrange and inspect.** Drag a tile to move it. Scroll to zoom, middle- or right-drag to pan, and click the zoom percentage to fit the layout again. **Shift + wheel** rotates the selected monitor in quarter turns. **Flipped** mirrors its preview immediately; the annotations stay readable.
3. **Set scale.** Edit one monitor, or enter an absolute scale under **All monitors** to stage the change for every enabled screen and reflow their positions together.
4. **Try the result.** **Apply changes** starts a 15-second trial. **Keep** accepts the live layout; **Restore** or letting the countdown expire returns to the previous one. Optional **Apply immediately** starts the same trial one second after the last edit. Keeping a layout for the next login is a compositor or profile-manager setting.

## Build and run

For x86-64 Linux, download the `.deb` or `.rpm` from [Releases](https://github.com/Marenz/wdisplays-rs/releases). Install the downloaded file with `sudo apt install ./wdisplays-rs_*.deb`, `sudo dnf install ./wdisplays-rs-*.rpm`, or `sudo zypper install ./wdisplays-rs-*.rpm`. Launch **wdisplays-rs** from your application menu or run `wdisplays-rs`. Packages use a distinct executable name so upstream `wdisplays` can remain installed.

You need Linux, Rust **1.92+**, a C toolchain, `pkg-config`, GTK 3 and Wayland development libraries, and GTK 3 layer-shell (`libgtk-layer-shell.so.0`). On Debian/Ubuntu, install the native dependencies with:

```sh
sudo apt install build-essential pkg-config libgtk-3-dev libgtk-layer-shell-dev libwayland-dev
```

```sh
git clone https://github.com/Marenz/wdisplays-rs.git
cd wdisplays-rs
cargo build --release --locked
./target/release/wdisplays
```

To explore with two simulated monitors and no changes to your desktop, run `WDISPLAYS_DEMO=1 ./target/release/wdisplays` from a graphical session.

### Compositor support

| Feature | Wayland requirement |
| --- | --- |
| Read fractional scale and apply mode, position, transform, or scale | `zwlr_output_manager_v1` (tested on River). Without it, discovery falls back to approximate, read-only GTK data. |
| Live contents inside the preview tiles | `ext_image_copy_capture_manager_v1` and `ext_output_image_capture_source_manager_v1`, with a supported shared-memory format |
| Identification labels on the physical screens | Layer-shell |

Live contents are enabled by default on the native Wayland backend. Frames are sampled to the tile’s pixel size, kept in memory, and frozen when the editor loses focus. Turn off **☰ → Show Screen Contents** to clear them. Monitor changes made outside the editor update the preview too.

## Contributing

Issues and pull requests are welcome, especially reports from other compositors, mixed-DPI setups, and rotated displays. For a bug report, include your compositor and version, monitor layout, expected result, and steps to reproduce. Demo-mode screenshots are useful without sharing your desktop contents.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The default test run skips hardware-dependent tests. Use an isolated compositor when testing changes that apply a layout.

## Credits and license

Thanks to **Jason Francis (cyclopsian)** and the original wdisplays contributors for the design and implementation this port builds on, to **artizirk** for maintaining the [upstream mirror](https://github.com/artizirk/wdisplays), and to **Simon Ser (emersion)** for [kanshi](https://github.com/emersion/kanshi), credited by upstream. This Rust edition is maintained by [Marenz](https://github.com/Marenz); its releases are separate from upstream’s.

Distributed under [GPL-3.0-or-later](LICENSE). The upstream-derived GTK UI resources in `resources/` are copyright © 2020 Jason Francis. See [upstream’s attribution manifest](https://github.com/artizirk/wdisplays/blob/master/.reuse/dep5) for its per-file credits.
