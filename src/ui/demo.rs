//! Demo mode for testing the UI without Wayland.
//!
//! Creates fake output heads to test form creation and UI updates.

use crate::state::{WdHead, WdMode, WdState, WlOutputTransform};

/// Populates the state with demo outputs for UI testing.
pub fn add_demo_outputs(state: &mut WdState) {
    // Output 1: eDP-1 (laptop display)
    state.heads.push(WdHead {
        id: 1,
        name: "eDP-1".into(),
        description: Some("Built-in Display".into()),
        physical_width: 344,
        physical_height: 193,
        modes: vec![
            WdMode {
                width: 1920,
                height: 1080,
                refresh: 60000,
                preferred: true,
            },
            WdMode {
                width: 1920,
                height: 1080,
                refresh: 144000,
                preferred: false,
            },
            WdMode {
                width: 1600,
                height: 900,
                refresh: 60000,
                preferred: false,
            },
        ],
        enabled: true,
        mode: Some(WdMode {
            width: 1920,
            height: 1080,
            refresh: 60000,
            preferred: true,
        }),
        custom_mode: crate::state::WdCustomMode {
            width: 0,
            height: 0,
            refresh: 0,
        },
        x: 0,
        y: 0,
        transform: WlOutputTransform::Normal,
        scale: 1.0,
        state: None,
        output: None,
        render: None,
        surface: None,
    });

    // Output 2: HDMI-A-1 (external monitor)
    state.heads.push(WdHead {
        id: 2,
        name: "HDMI-A-1".into(),
        description: Some("Dell U2720Q".into()),
        physical_width: 597,
        physical_height: 336,
        modes: vec![
            WdMode {
                width: 3840,
                height: 2160,
                refresh: 60000,
                preferred: true,
            },
            WdMode {
                width: 2560,
                height: 1440,
                refresh: 60000,
                preferred: false,
            },
            WdMode {
                width: 1920,
                height: 1080,
                refresh: 60000,
                preferred: false,
            },
        ],
        enabled: true,
        mode: Some(WdMode {
            width: 3840,
            height: 2160,
            refresh: 60000,
            preferred: true,
        }),
        custom_mode: crate::state::WdCustomMode {
            width: 0,
            height: 0,
            refresh: 0,
        },
        x: 1920,
        y: 0,
        transform: WlOutputTransform::Normal,
        scale: 2.0,
        state: None,
        output: None,
        render: None,
        surface: None,
    });
}
