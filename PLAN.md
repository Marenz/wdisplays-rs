# wdisplays Rust Port — Implementation Plan

> ✅ Phase 0 done
> 🔄 Progress tracked below

---

## Phase 0: UI Wiring (IN PROGRESS)

### 0.1 Load UI from Builder Files
- [x] Create programmatic UI layout matching `wdisplays.ui`
- [x] HeaderBar with zoom controls + menu button
- [x] Paned layout: canvas (left) | forms (right)
- [x] StackSwitcher + Stack for per-output forms
- [x] InfoBar for error messages (hidden by default)
- [x] Menu popover (Auto-apply, Screen capture, Overlay names)

### 0.2 Connect All Signals/Callbacks
- [x] Window close request → quit
- [x] Zoom in/out/reset button clicks
- [x] Auto-apply/capture/overlay toggles in menu
- [x] InfoBar response (close)
- [ ] `enabled` toggle → sensitivity + update_ui
- [ ] Spin buttons (scale, pos_x, pos_y, width, height, refresh) → update_ui
- [ ] `flipped` toggle → update_ui
- [ ] Rotation selection → update_ui
- [ ] Mode selection → update_entries + update_ui
- [ ] Apply/Cancel button workflow (header stack switching)
- [ ] Canvas scroll event → update scroll offsets
- [ ] Canvas mouse events (click, drag, hover, zoom)

### 0.3 Show the UI
- [x] Window shows with HeaderBar, Paned, Stack, StackSwitcher
- [x] Placeholder canvas area (label, will be GLArea)
- [x] Placeholder form page ("No outputs connected")
- [ ] Per-output head forms (dynamic, created when heads appear)
- [ ] `update_ui()` callback that recalculates canvas sizes
- [ ] `has_changes()` diff check against current head state
- [x] HeadForm struct with all fields matching `head.ui` pattern

---

## Phase 1: GTK Canvas & Rendering

### 1.1 Custom GLCanvas
- [ ] Implement `wd_gl_viewport` — custom `gtk::GLArea` wrapper
- [ ] Hook realize/render/unrealize signals
- [ ] Enable ES + alpha
- [ ] Add input event masks: motion, button press/release, scroll, enter/leave

### 1.2 OpenGL Setup (port render.c)
- [ ] Shader compilation (vertex + fragment)
- [ ] Three vertex buffer types: `TEXTURE_BUFFER`, `COLOR_BUFFER`, `LINE_BUFFER`
- [ ] `wd_gl_setup()` — create shaders, buffers, programs
- [ ] `wd_gl_cleanup()` — destroy shaders, buffers

### 1.3 Canvas Draw Pipeline
- [ ] `queue_canvas_draw()` — themed color lookup, head position calculation
- [ ] Read form values → build `WdRenderHeadData`
- [ ] Compute x1,y1,x2,y2 in canvas space
- [ ] `update_cursor()` — hover detection, cursor set
- [ ] Tick callback — hover/click animations, re-render scheduling

### 1.4 Mouse/Keyboard Interaction
- [ ] Left-click: select/drag head
- [ ] Middle-click drag: pan canvas
- [ ] Ctrl+Scroll: zoom in/out
- [ ] Plain Scroll: scroll canvas
- [ ] Drag with snap-to-grid positioning
- [ ] Enter/Leave event handling

### 1.5 Canvas Sizing
- [ ] `update_canvas_size()` — compute bounds from enabled heads + margins
- [ ] `update_scroll_size()` — set adjustment values
- [ ] Handle resize events

---

## Phase 2: Wayland Integration

### 2.1 Wayland Connection
- [ ] Connect to Wayland display
- [ ] Register protocol globals
- [ ] Verify compositor support
- [ ] Monitor add/remove detection

### 2.2 Output Management (port outputs.c)
- [ ] `zxdg_output_manager_v1` listener
- [ ] `zwlr_output_manager_v1` listener
- [ ] `zwlr_output_head` parsing
- [ ] Output add/remove lifecycle

### 2.3 Frame Capture
- [ ] `zwlr_screencopy_manager` setup
- [ ] `wd_capture_frame()` — queue capture
- [ ] Frame buffer handling (shm/DMAbuf)
- [ ] `wd_capture_wait()` — sync

### 2.4 State Application
- [ ] `wd_apply_state()` — send config via `zwlr_output_configuration_v1`
- [ ] Configuration responses (succeeded/failed/cancelled)
- [ ] `has_changes()` — diff form values vs. live state
- [ ] `apply_pending` guard — debounce applies
- [ ] Auto-apply mode

---

## Phase 3: Overlay System

### 3.1 Layer-Shell Overlay (port overlay.c)
- [ ] `zwlr_layer_shell_v1` setup
- [ ] Per-output `zwlr_layer_surface_v1`
- [ ] Cairo/Pango text rendering
- [ ] `wd_redraw_overlay()`, `wd_destroy_overlay()`, `wd_create_overlay()`

---

## Phase 4: Polish & Optimization

### 4.1 Error Handling
- [ ] Wayland connect failure → error dialog
- [ ] Apply failure → user-friendly error message
- [ ] Global error recovery

### 4.2 Performance
- [ ] On-demand re-render
- [ ] Debounce rapid form changes
- [ ] Async frame capture

### 4.3 UX Polish
- [ ] Keyboard shortcuts
- [ ] Smooth animations
- [ ] State persistence

---

## Phase 5: Testing & Release

### 5.1 Testing
- [ ] Unit tests for state transitions
- [ ] Render math tests
- [ ] Snap-to-grid algorithm tests

### 5.2 Packaging
- [ ] Cargo.toml metadata
- [ ] Desktop entry
- [ ] README with install instructions

---

## Effort Estimates

| Phase | Effort |
|-------|--------|
| Phase 0: UI Wiring | ~1-2 days (✅ done) |
| Phase 1: Canvas & Rendering | ~2-3 days |
| Phase 2: Wayland | ~3-4 days |
| Phase 3: Overlay | ~1 day |
| Phase 4: Polish | ~1 day |
| Phase 5: Tests & Release | ~1 day |

**Total: ~8-11 days remaining**

## Status

Last updated: (see git log)
