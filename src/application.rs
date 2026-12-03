//! wdisplays - A graphical application for configuring displays in Wayland compositors.

use gtk::prelude::*;

use crate::{compositor, error::WdError, identify, state, ui};

pub fn run() -> Result<(), WdError> {
    // Initialize logging
    tracing_subscriber::fmt().init();
    tracing::info!("Starting wdisplays");

    // Use demo mode if explicitly requested or not on Wayland
    let use_demo =
        std::env::var("WDISPLAYS_DEMO").is_ok() || std::env::var("WAYLAND_DISPLAY").is_err();

    if !use_demo && std::env::var("WAYLAND_DISPLAY").is_err() {
        tracing::error!("This program is only usable on Wayland sessions");
        return Err(WdError::Wayland("Not running on Wayland".into()));
    }

    // Initialize GTK before any widget creation
    if gtk::init().is_err() {
        tracing::error!("Failed to initialize GTK");
        return Err(WdError::gtk("Failed to initialize GTK"));
    }

    // Create application
    let app = gtk::Application::new(
        Some("com.github.swaywm.wdisplays"),
        gtk::gio::ApplicationFlags::empty(),
    );

    let mut state = state::WdState::new();
    state.init_gtk_widgets();

    if use_demo {
        state.output_backend = state::OutputBackend::Demo;
        tracing::info!("Running in demo mode with fake outputs");
        ui::demo::add_demo_outputs(&mut state);
    } else {
        // Detect real monitors via GDK (works on both X11 and Wayland)
        match compositor::snapshot() {
            Ok(heads) => {
                state.output_backend = state::OutputBackend::Wayland;
                state.heads = heads;
            }
            Err(err) => {
                tracing::warn!(
                    "Compositor output query unavailable ({err}); using approximate GTK geometry and integer scales"
                );
                detect_monitors(&mut state);
            }
        }
        tracing::info!("Detected {} monitor(s)", state.heads.len());
    }

    // GTK callbacks share the existing Arc-based UI API on the main thread only.
    #[expect(clippy::arc_with_non_send_sync)]
    let state = std::sync::Arc::new(std::sync::Mutex::new(state));
    if matches!(
        state.lock().unwrap().output_backend,
        state::OutputBackend::Wayland
    ) {
        let live_state = state.clone();
        if let Err(e) = compositor::watch(move |heads| ui::update::sync_live(&live_state, heads)) {
            tracing::warn!("Cannot watch output changes: {e}");
        }
    }

    app.connect_activate(move |app| {
        tracing::info!("Application activated, creating window");
        let window = ui::app::setup_window(&state);
        tracing::info!("Window created, resetting heads");

        // Populate forms from detected/demo outputs
        ui::update::ui_reset_heads(&state);

        tracing::info!("Heads reset, showing window");
        window.set_application(Some(app));
        window.set_default_size(1200, 800);
        window.show_all();
        if !use_demo {
            identify::show(&window, &state);
        }
        tracing::info!("Window shown");
    });

    app.run();
    Ok(())
}

/// Detects connected monitors via GDK and populates the state.
/// Works on both X11 and Wayland through GTK's cross-platform abstraction.
fn detect_monitors(state: &mut state::WdState) {
    let display = match gtk::gdk::Display::default() {
        Some(d) => d,
        None => {
            tracing::warn!("No default GDK display available");
            return;
        }
    };

    let n_monitors = display.n_monitors();
    tracing::debug!("GDK reports {} monitor(s)", n_monitors);

    for i in 0..n_monitors {
        let monitor = match display.monitor(i) {
            Some(m) => m,
            None => continue,
        };

        let geom = monitor.geometry();
        let scale = monitor.scale_factor() as f64;
        let width_mm = monitor.width_mm();
        let height_mm = monitor.height_mm();
        let refresh_rate = monitor.refresh_rate(); // in mHz, -1 if unknown
        let model = monitor.model().unwrap_or_default().to_string();
        let manufacturer = monitor.manufacturer().unwrap_or_default().to_string();

        // Build a descriptive name from the model
        let name = format!("Monitor-{i}");

        let description = if !manufacturer.is_empty() && !model.is_empty() {
            Some(format!("{manufacturer} {model}"))
        } else if !model.is_empty() {
            Some(model)
        } else {
            Some(format!("Display {}", i))
        };

        let preferred_mode = state::WdMode {
            width: geom.width() * monitor.scale_factor(),
            height: geom.height() * monitor.scale_factor(),
            refresh: if refresh_rate > 0 {
                refresh_rate
            } else {
                60_000
            },
            preferred: true,
        };

        let head = state::WdHead {
            id: (i + 1) as u32,
            name,
            description,
            physical_width: width_mm,
            physical_height: height_mm,
            modes: vec![preferred_mode.clone()],
            enabled: true,
            mode: Some(preferred_mode),
            custom_mode: state::WdCustomMode {
                width: geom.width(),
                height: geom.height(),
                refresh: if refresh_rate > 0 {
                    refresh_rate
                } else {
                    60_000
                },
            },
            x: geom.x(),
            y: geom.y(),
            transform: state::WlOutputTransform::Normal,
            scale,
            output: None,
            render: None,
            surface: None,
        };

        tracing::debug!(
            "Monitor {}: {} at ({},{}) {}x{} scale={}",
            i,
            head.description.as_deref().unwrap_or("Unknown"),
            geom.x(),
            geom.y(),
            geom.width(),
            geom.height(),
            scale,
        );

        state.heads.push(head);
    }
}
