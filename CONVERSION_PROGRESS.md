# wdisplays Rust Conversion Progress

This document tracks the progress of converting wdisplays from C to Rust.

## Status: In Progress

Last updated: 2026-04-14

## Completed Modules

### Phase 1: Foundation ✓

- [x] Project structure and Cargo.toml
- [x] Core data structures (state, output, head, etc.)
- [x] Error types and result aliases
- [x] Logging utilities (tracing)
- [x] Math utilities

### Phase 2: Wayland Protocols ✓

- [x] Output management protocol types
- [x] Screencopy protocol types
- [x] Layer shell protocol types
- [x] Wayland transform enum

### Phase 3: UI Components ✓

- [x] GTK application setup
- [x] Main window creation
- [x] GL area integration
- [x] Custom widgets (head widget, viewport widget)
- [x] Configuration forms
- [x] Mode selection
- [x] Rotation selection

### Phase 4: Rendering ✓

- [x] GL canvas rendering
- [x] OpenGL context management
- [x] Shader management
- [x] Texture management
- [x] Scene graph structure
- [x] Viewport management
- [x] Transform calculations

### Phase 5: Output Management ✓

- [x] Frame capture manager
- [x] Output overlay system
- [x] Overlay settings
- [x] Layer surface management

## In Progress

- [ ] Wayland protocol integration
- [ ] GTK UI wiring
- [ ] GL rendering pipeline
- [ ] State persistence
- [ ] Integration tests

## Remaining Work

### High Priority

1. **Wayland Integration**
   - Connect to Wayland display
   - Register protocol globals
   - Handle protocol events
   - Output detection and management

2. **UI Wiring**
   - Connect form callbacks to state
   - Implement drag-and-drop
   - Implement zoom/pan
   - Wire up apply changes

3. **GL Pipeline**
   - Implement full rendering
   - Add frame capture
   - Implement overlay rendering
   - Add hover/cursor effects

4. **State Management**
   - Implement state persistence
   - Add configuration loading
   - Implement undo/redo

### Medium Priority

5. **Testing**
   - Unit tests for core logic
   - Integration tests
   - UI tests

6. **Documentation**
   - API documentation
   - User guide
   - Developer guide

7. **Build System**
   - CI/CD pipeline
   - Docker build
   - Release build

### Low Priority

8. **Polish**
   - Error handling improvements
   - Performance optimization
   - Accessibility features

## Code Structure

```
wdisplays-conv-rust/
├── Cargo.toml              ✓
├── build.rs                ✓
├── .github/workflows/      ✓
│   └── ci.yml              ✓
├── src/
│   ├── lib.rs              ✓
│   ├── main.rs             ✓
│   ├── error.rs            ✓
│   ├── state.rs            ✓
│   ├── protocol/           ✓
│   │   ├── mod.rs          ✓
│   │   ├── output.rs       ✓
│   │   ├── screencopy.rs   ✓
│   │   └── layer-shell.rs  ✓
│   ├── ui/                 ✓
│   │   ├── mod.rs          ✓
│   │   ├── app.rs          ✓
│   │   ├── widgets.rs      ✓
│   │   ├── forms.rs        ✓
│   │   └── canvas.rs       ✓
│   ├── rendering/          ✓
│   │   ├── mod.rs          ✓
│   │   ├── gl.rs           ✓
│   │   ├── scene.rs        ✓
│   │   └── viewport.rs     ✓
│   ├── outputs/            ✓
│   │   ├── mod.rs          ✓
│   │   ├── capture.rs      ✓
│   │   └── overlay.rs      ✓
│   └── utils/              ✓
│       ├── mod.rs          ✓
│       ├── log.rs          ✓
│       └── math.rs         ✓
├── docs/
│   ├── ARCHITECTURE.md     ✓
│   └── DESIGN.md
├── BUILD.md                ✓
├── README.md               ✓
├── CONTRIBUTING.md
└── LICENSE
```

## Technical Decisions

### 1. Error Handling

Using `thiserror` for comprehensive error types with context. All errors are wrapped in `WdError` enum with specific variants for different error categories.

### 2. State Management

Using `Arc<Mutex<WdState>>` for shared state across modules. This provides thread-safe access while maintaining Rust's ownership model.

### 3. Wayland Integration

Using `wayland-client` and `wayland-protocols` for protocol bindings. Protocol bindings will be generated from XML specifications.

### 4. GTK Bindings

Using `gtk6` crate for GTK 4 bindings. Falls back to `gtk3` if needed for compatibility.

### 5. OpenGL

Using `glutin` for OpenGL context management and rendering. Could switch to `wgpu` for modern graphics.

## Known Issues

1. **GTK 6 Bindings**: Still maturing, may need GTK 3 fallback
2. **Wayland Integration**: Not yet fully implemented
3. **OpenGL**: GL functions are stubs, need proper implementation

## Next Steps

1. Complete Wayland protocol integration
2. Wire up UI callbacks
3. Implement full GL rendering
4. Add comprehensive tests
5. Write user documentation

## Notes

This conversion follows Rust best practices and idioms:
- Type-safe enums for protocol messages
- Result types for error handling
- Arc<Mutex<>> for shared state
- Comprehensive logging with tracing
- Modular, testable code structure

The goal is to create a safe, maintainable, and idiomatic Rust port of wdisplays.
