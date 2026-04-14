# wdisplays

A graphical application for configuring displays in Wayland compositors.

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://spdx.org/licenses/MIT.html)

## Overview

wdisplays is a graphical application for configuring displays in Wayland compositors. It borrows some code from [kanshi](https://github.com/emersion/kanshi). It should work in any compositor that implements the wlr-output-management-unstable-v1 protocol, including [Sway](https://github.com/swaywm/sway).

The goal of this project is to allow precise adjustment of display settings in kiosks, digital signage, and other elaborate multi-monitor setups.

![Screenshot](wdisplays.png)

## Features

- **Visual Layout Editor**: Drag and drop outputs to arrange them in virtual space
- **Mode Selection**: Choose from predefined or custom display modes
- **Rotation & Flip**: Rotate outputs 90/180/270 degrees or flip horizontally
- **Scaling**: Adjust display scaling for high-DPI monitors
- **Live Preview**: See screen contents as you adjust settings
- **Snap to Grid**: Outputs snap to each other for easy alignment
- **Panning**: Middle-click drag to pan the viewport
- **Zoom**: Ctrl+scroll or buttons to zoom in/out
- **Overlays**: Option to show screen names for identification

## Requirements

- **OS**: Linux (Wayland session required)
- **Wayland Compositor**: Must support wlr-output-management-unstable-v1
- **GTK**: GTK 3 or GTK 4
- **OpenGL**: For rendering the viewport

## Building

See [BUILD.md](BUILD.md) for detailed build instructions.

```bash
# Clone the repository
git clone https://github.com/swaywm/wdisplays-conv-rust.git
cd wdisplays-conv-rust

# Build
cargo build

# Run
cargo run
```

## Usage

1. Launch wdisplays in a Wayland session
2. The left panel shows a visual representation of your outputs
3. Drag outputs to reposition them in virtual space
4. Click an output to edit its properties:
   - Enable/Disable
   - Scale factor
   - Position (x, y)
   - Display mode (width, height, refresh rate)
   - Rotation
   - Flip
5. Make adjustments in the right panel
6. Click "Apply" to apply changes to the compositor

### Keyboard Shortcuts

- **Ctrl+Scroll**: Zoom in/out
- **Middle-click drag**: Pan viewport
- **Left-click drag**: Move output (with Shift: disable snapping)

### Menu Options

- **Automatically Apply Changes**: Enable to auto-apply all changes (use with caution!)
- **Show Screen Contents**: Toggle live preview of screen contents
- **Overlay Screen Names**: Show large names on outputs for identification

## FAQ

### What is this?

It's intended to be the Wayland equivalent of an xrandr GUI, like [ARandR](https://christian.amsuess.com/tools/arandr/).

### Help, I get errors and/or crashes!

Make sure your wlroots and sway are up-to-date. Particularly, you need a git revision of wlroots from [this commit](https://github.com/swaywm/wlroots/commit/724b5e1b8d742a8429f4431ae1a55d7d26cb92ae) (or later) or your compositor may crash when adding/removing displays.

Alternatively, you can try to disable the "Show Screen Contents" option.

### I'm using Sway, why aren't my display settings saved when I log out?

Sway, like i3, doesn't save any settings unless you put them in the config file. See man `sway-output`. If you want to have multiple configurations depending on the monitors connected, you'll need to use an external program like [kanshi](https://github.com/emersion/kanshi).

## Technical Details

This is a complete port of the original C implementation to Rust, following Rust best practices:

- **Type Safety**: All Wayland protocol messages are type-safe enums
- **Memory Safety**: Leverages Rust's ownership system; no manual memory management
- **Error Handling**: Comprehensive error types with context
- **Testing**: Unit tests for core logic, integration tests for UI
- **Documentation**: Full documentation for all public APIs

### Architecture

See [ARCHITECTURE.md](docs/ARCHITECTURE.md) for detailed architecture information.

### Key Differences from C Version

- Uses `Arc<Mutex<>>` for shared state instead of global variables
- Wayland protocol bindings are generated from XML specifications
- Error handling uses `Result<T, WdError>` instead of returning error codes
- Logging uses `tracing` instead of `printf`/`fprintf`
- GUI uses GTK Rust bindings instead of GTK C API

## Development

### Code Style

- Use `clippy` for linting: `cargo clippy`
- Format with `rustfmt`: `cargo fmt`
- Run tests: `cargo test`

### Contributing

Contributions are welcome! Please see the contributing guidelines for details.

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.

## Credits

- Original C implementation by [cyclopsian](https://github.com/cyclopsian)
- Wayland protocol specifications by [wlr](https://gitlab.freedesktop.org/wlroots/wlroots)
- Based on [kanshi](https://github.com/emersion/kanshi) concepts

## Related Projects

- [kanshi](https://github.com/emersion/kanshi): Dynamic display configuration
- [sway](https://github.com/swaywm/sway): Wayland compositor
- [wlroots](https://gitlab.freedesktop.org/wlroots/wlroots): Wayland library
