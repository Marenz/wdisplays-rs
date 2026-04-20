# Building wdisplays in Rust

This document describes how to build the Rust port of wdisplays.

## Prerequisites

### System Dependencies

```bash
# Ubuntu/Debian (GTK 3)
sudo apt install build-essential libgtk-3-dev libepoxy-dev libwayland-dev \
    libpango1.0-dev libcairo2-dev libgdk-pixbuf2.0-dev meson ninja

# Or for Fedora (GTK 3)
sudo dnf install gtk3-devel epoxy-devel wayland-devel \
    pango-devel cairo-devel gdk-pixbuf2-devel meson ninja-build
```

### Rust Toolchain

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Ensure you have Rust 1.92 or later (required by latest gtk4)
rustup update stable
rustup default stable
```

## Building

### Development Build

```bash
cd /home/marenz/Projects/wdisplays-conv-rust
cargo build
```

### Release Build

```bash
cargo build --release
```

### Run Tests

```bash
cargo test
```

### Run the Application

```bash
cargo run
```

Or with release binary:

```bash
cargo run --release
```

## Build Configuration

### Feature Flags

Currently, no feature flags are defined. Future versions may include:

- `wayland-protocols` - Wayland protocol bindings (default)
- `debug` - Enable debug assertions and logging
- `testing` - Include test binaries

### Platform-Specific Build

```bash
# Linux (default)
cargo build --target x86_64-unknown-linux-gnu

# macOS (requires additional dependencies)
cargo build --target x86_64-apple-darwin

# Cross-compilation example
cargo build --target x86_64-unknown-linux-musl
```

## Troubleshooting

### Wayland Display Not Found

If you get errors about no Wayland display:

1. Ensure you're running in a Wayland session (not X11)
2. Check `echo $XDG_SESSION_TYPE` - should return `wayland`
3. Log out and log back in to your Wayland session

### GTK Errors

If you see GTK initialization errors:

1. Ensure GTK3 development libraries are installed
2. Check your GTK version: `gtk-query.theme-resources --version`
3. Try setting `GTK_THEME=Adwaita` as an environment variable

### OpenGL Errors

If you see GL errors on startup:

1. Ensure you have OpenGL drivers installed
2. Check your GPU is supported: `glxinfo | grep "OpenGL"`
3. Try setting `WGPU_BACKEND=vulkan` or `WGPU_BACKEND=gl`

### Cargo Build Errors

If you get compilation errors:

1. Update your Rust toolchain: `rustup update`
2. Clean and rebuild: `cargo clean && cargo build`
3. Check for dependency issues: `cargo tree`

## Performance Tips

### Enable Debug Symbols

```bash
RUSTFLAGS="-C debuginfo=2" cargo build
```

### Optimize for Size

```bash
CARGO_PROFILE_DEV_OPT_LEVEL=1 cargo build
```

### Enable LTO

```bash
CARGO_PROFILE_DEV_LTO=true cargo build
```

## CI/CD

The project uses GitHub Actions for continuous integration. See `.github/workflows/ci.yml` for details.

## License

This project is licensed under the MIT License. See LICENSE for details.
