# wdisplays Rust Architecture

## Project Structure

```
wdisplays-conv-rust/
├── Cargo.toml                 # Package manifest
├── .gitignore                 # Git ignore rules
├── BUILD.md                   # Build instructions
├── README.md                  # User documentation
├── docs/
│   ├── ARCHITECTURE.md        # This file
│   └── DESIGN.md              # Detailed design decisions
└── src/
    ├── lib.rs                 # Library root
    ├── main.rs                # Application entry point
    ├── error.rs               # Error types
    ├── state.rs               # Core state management
    ├── config.rs              # Configuration handling
    ├── protocol/
    │   ├── mod.rs             # Protocol module root
    │   ├── output.rs          # wlr-output-management
    │   ├── screencopy.rs      # wlr-screencopy
    │   └── layer-shell.rs     # wlr-layer-shell-v1
    ├── ui/
    │   ├── mod.rs             # UI module root
    │   ├── app.rs             # GTK application
    │   ├── widgets.rs         # Custom widgets
    │   ├── forms.rs           # Configuration forms
    │   └── canvas.rs          # GL canvas
    ├── rendering/
    │   ├── mod.rs             # Rendering module root
    │   ├── gl.rs              # OpenGL operations
    │   ├── scene.rs           # Scene graph
    │   └── viewport.rs        # Viewport management
    ├── outputs/
    │   ├── mod.rs             # Output management root
    │   ├── capture.rs         # Frame capture
    │   └── overlay.rs         # Screen overlays
    └── utils/
        ├── mod.rs             # Utils module root
        ├── log.rs             # Logging setup
        └── math.rs            # Math utilities
```

## Core Types

### State Management

```rust
pub struct WdState {
    // Wayland globals
    pub xdg_output_manager: Option<Weak<zxdg_output_manager_v1>>,
    pub output_manager: Option<Weak<zwlr_output_manager_v1>>,
    pub copy_manager: Option<Weak<zwlr_screencopy_manager_v1>>,
    pub layer_shell: Option<Weak<zwlr_layer_shell_v1>>,
    pub shm: Option<Weak<wl_shm>>,
    
    // Output list
    pub outputs: Vec<WdOutput>,
    
    // UI components
    pub header_stack: gtk::prelude::GtkStack,
    pub stack: gtk::prelude::GtkBox,
    pub scroller: gtk::prelude::GtkScrolledWindow,
    pub canvas: gtk::prelude::GtkGLArea,
    pub spinner: gtk::prelude::GtkSpinner,
    
    // State flags
    pub apply_pending: bool,
    pub autoapply: bool,
    pub capture: bool,
    pub show_overlay: bool,
    pub zoom: f64,
}
```

### Output

```rust
pub struct WdOutput {
    pub name: String,
    pub xdg_output: Weak<zxdg_output_v1>,
    pub wl_output: Weak<wl_output>,
    pub frames: Vec<WdFrame>,
    pub overlay_window: Option<gtk::prelude::GtkWindow>,
    pub overlay_surface: Option<Weak<zwlr_layer_surface_v1>>,
}
```

### Head (Output Head)

```rust
pub struct WdHead {
    pub id: u32,
    pub name: String,
    pub description: Option<String>,
    pub physical_width: i32,
    pub physical_height: i32,
    pub modes: Vec<WdMode>,
    
    pub enabled: bool,
    pub mode: Option<WdMode>,
    pub custom_mode: WdCustomMode,
    pub x: i32,
    pub y: i32,
    pub transform: WlOutputTransform,
    pub scale: f64,
    
    pub render: Option<WdRenderHeadData>,
    pub surface: Option<cairo::Surface>,
}
```

## Rendering Pipeline

```
1. Frame Capture (screencopy protocol)
   └─> zwlr_screencopy_frame_v1
   
2. Frame Buffer Creation (shm protocol)
   └─> wl_buffer
   
3. OpenGL Texture Upload
   └─> glTexImage2D
   
4. GL Scene Rendering
   └─> glClear + glDrawArrays (rectangles)
   └─> Pango text rendering
```

## Error Handling

```rust
#[derive(thiserror::Error, Debug)]
pub enum WdError {
    #[error("Wayland error: {0}")]
    Wayland(String),
    
    #[error("GTK error: {0}")]
    Gtk(#[from] gtk::prelude::Error),
    
    #[error("GL error: {0}")]
    Gl(String),
    
    #[error("Output management error: {0}")]
    Output(String),
    
    #[error("Configuration error: {0}")]
    Config(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
```

## Logging

```rust
pub mod log {
    pub fn init() -> Result<(), anyhow::Error> {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .init();
        Ok(())
    }
    
    pub fn info(msg: impl Into<String>) {
        tracing::info!("{}", msg.into());
    }
    
    pub fn error(msg: impl Into<String>) {
        tracing::error!("{}", msg.into());
    }
}
```

## Build System

```bash
# Development
cargo build

# Release
cargo build --release

# Test
cargo test

# Run
cargo run
```

## Key Design Principles

1. **Ownership**: Use `Arc<Mutex<>>` for shared state
2. **Type Safety**: Use enums for Wayland protocol messages
3. **Error Handling**: Comprehensive error types with context
4. **Testing**: Unit tests for core logic, integration tests for UI
5. **Documentation**: Docs for all public APIs
