# wdisplays Rust Port — Implementation Plan

Last updated: 2026-04-22

## Current Status

The app opens a window with:
- HeaderBar with zoom controls + menu, title/apply stack switching
- Paned layout: canvas (left) | output forms (right)
- Two demo output tabs (eDP-1, HDMI-A-1) populated with fake data
- Menu with auto-apply/capture/overlay toggles
- InfoBar for errors (hidden by default)
- All form callbacks wired to update_ui()
- Canvas renders colored rectangles with borders via Cairo/DrawingArea
- Mode selection combo box per output (populates from head.modes, updates width/height/refresh on select)
- Left-click drag-to-reposition heads on canvas with snap-to-grid (50px grid)
- Middle/right-click canvas panning
- Cancel button resets all forms to current head values

**To see it run:** `WDISPLAYS_DEMO=1 cargo run`

---

## Phase 0: UI Wiring

### 0.1 Window Layout
- [x] HeaderBar with zoom + menu button
- [x] Paned layout: canvas (left) | forms (right)
- [x] StackSwitcher + Stack for per-output forms
- [x] InfoBar for error messages
- [x] Menu popover (auto-apply, capture, overlay)

### 0.2 Form Creation
- [x] HeadForm struct with all fields: enabled, description, physical_size, scale, pos_x/y, width/height, refresh, rotation, flipped
- [x] Demo mode with fake outputs (WDISPLAYS_DEMO=1)
- [x] ui_reset_heads() creates forms per output
- [x] ui_reset_head() updates specific fields

### 0.3 Signal Callbacks
- [x] Window close → quit
- [x] Zoom in/out/reset → state mutation + update zoom label
- [x] Auto-apply/capture/overlay toggles → state mutation
- [x] InfoBar response → hide
- [x] enabled toggle → update_sensitivity + update_ui
- [x] All spin buttons → update_ui (recalculate canvas)
- [x] flipped toggle → update_ui
- [x] Rotation selection → update_ui
- [x] Mode selection → combo populates from head.modes, updates width/height/refresh on select
- [x] Apply/Cancel header switching (stack in HeaderBar center)
- [x] Cancel button resets forms to current head values
- [x] Left-click drag-to-reposition heads with snap-to-grid (50px)
- [x] Middle/right-click canvas panning
- [ ] Canvas hover cursor changes

### 0.4 Remaining Phase 0 Work
- [x] update_ui() → recalculate canvas, queue draw, update apply header
- [x] has_changes() → diff form values vs head state
- [x] Cancel → reset all forms to original values
- [ ] Apply state → send config to compositor (Wayland integration)

---

## Phase 1: Canvas & Rendering

### 1.1 Custom GLCanvas
- [x] Replace canvas placeholder with DrawingArea
- [ ] Implement wd_gl_viewport custom GLArea widget (for live screencopy)
- [ ] Hook realize/render/unrealize signals
- [ ] Enable ES + alpha

### 1.2 OpenGL Setup (port render.c)
- [ ] Shader compilation (vertex + fragment)
- [ ] Three vertex buffer types: TEXTURE, COLOR, LINE
- [ ] wd_gl_setup() / wd_gl_cleanup()
- [x] WdShader, WdProgram, WdTexture, WdVertexBuffer structs

### 1.3 Canvas Draw Pipeline
- [x] queue_canvas_draw() — theme colors, head positions
- [x] Read form values → build WdRenderHeadData
- [x] Compute x1,y1,x2,y2 in canvas space
- [ ] update_cursor() — hover detection
- [ ] Tick callback — animations

### 1.4 Mouse/Keyboard Interaction
- [x] Left-click: hit-test heads for drag reposition
- [x] Middle-click drag: pan canvas
- [x] Ctrl+Scroll: zoom (via zoom buttons + scroll handler)
- [x] Drag with snap-to-grid (50px grid snapping)
- [ ] Enter/Leave events for hover effects

### 1.5 Canvas Sizing
- [x] update_canvas_size() from enabled heads + margins
- [x] update_scroll_size() — adjustment values

---

## Phase 2: Wayland Integration

### 2.1 Wayland Connection
- [ ] Connect to Wayland display via GDK
- [ ] Register protocol globals
- [ ] Verify compositor support (wlr-output-management, xdg-output)
- [ ] Monitor add/remove via GDK signals

### 2.2 Output Management (port outputs.c)
- [ ] zwlr_output_manager_v1 listener
- [ ] zwlr_output_head parsing (name, description, modes, transform, scale, position)
- [ ] zxdg_output_manager_v1 listener
- [ ] Output add/remove lifecycle

### 2.3 Frame Capture
- [ ] zwlr_screencopy_manager_v1 setup
- [ ] wd_capture_frame() — queue capture
- [ ] Frame buffer handling
- [ ] wd_capture_wait() — sync

### 2.4 State Application
- [ ] wd_apply_state() via zwlr_output_configuration_v1
- [ ] Configuration responses (succeeded/failed/cancelled)
- [ ] has_changes() diff
- [ ] apply_pending guard
- [ ] Auto-apply mode

---

## Phase 3: Overlay System

### 3.1 Layer-Shell Overlay (port overlay.c)
- [ ] zwlr_layer_shell_v1 setup
- [ ] Per-output label surfaces
- [ ] Cairo/Pango text rendering
- [ ] Show/hide/destroy overlay

---

## Phase 4: Polish

### 4.1 Error Handling
- [ ] Wayland connect failure → error dialog
- [ ] Apply failure → user message
- [ ] Global error recovery

### 4.2 Performance
- [ ] On-demand re-render
- [ ] Debounce rapid form changes

### 4.3 UX
- [ ] Keyboard shortcuts
- [ ] Smooth hover/click animations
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

| Phase | Status |
|-------|--------|
| Phase 0: UI Wiring | ~98% done (mode combo + drag-to-reposition added) |
| Phase 1: Canvas & Rendering | ~30% done (Cairo drawing works, needs GL for screencopy) |
| Phase 2: Wayland | Not started |
| Phase 3: Overlay | Not started |
| Phase 4: Polish | Not started |
| Phase 5: Tests & Release | Not started |