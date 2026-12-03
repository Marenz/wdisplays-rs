//! Short-lived monitor labels. Pin each layer surface to the GDK monitor
//! whose connector name we display; identical monitor models are common.
use glib::translate::ToGlibPtr;
use gtk::prelude::*;

// GTK 3 layer-shell's stable runtime ABI (no development headers needed).
#[link(
    name = "libgtk-layer-shell.so.0",
    kind = "dylib",
    modifiers = "+verbatim"
)]
unsafe extern "C" {
    fn gtk_layer_is_supported() -> i32;
    fn gtk_layer_init_for_window(w: *mut gtk::ffi::GtkWindow);
    fn gtk_layer_set_monitor(w: *mut gtk::ffi::GtkWindow, m: *mut gdk::ffi::GdkMonitor);
    fn gtk_layer_set_anchor(w: *mut gtk::ffi::GtkWindow, edge: i32, anchor: i32);
    fn gtk_layer_set_margin(w: *mut gtk::ffi::GtkWindow, edge: i32, margin: i32);
    fn gtk_layer_set_layer(w: *mut gtk::ffi::GtkWindow, layer: i32);
    fn gtk_layer_set_exclusive_zone(w: *mut gtk::ffi::GtkWindow, zone: i32);
}

pub const PALETTE: [[u8; 3]; 4] = [
    [46, 102, 150],
    [33, 120, 107],
    [107, 82, 153],
    [151, 74, 37],
];
pub fn color(index: usize) -> [u8; 3] {
    PALETTE[index % PALETTE.len()]
}

pub fn show(parent: &gtk::Window, state: &std::sync::Mutex<crate::state::WdState>) {
    if std::env::var_os("WDISPLAYS_DEMO").is_some() || unsafe { gtk_layer_is_supported() } == 0 {
        return;
    }
    let display = parent.display();
    let screen = display.default_screen();
    for i in 0..display.n_monitors() {
        let Some(monitor) = display.monitor(i) else {
            continue;
        };
        let plug: Option<glib::GString> = unsafe {
            glib::translate::from_glib_full(gdk::ffi::gdk_screen_get_monitor_plug_name(
                screen.to_glib_none().0,
                i,
            ))
        };
        let name = plug
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("Monitor-{i}"));
        let toast = gtk::Window::new(gtk::WindowType::Toplevel);
        let index = state
            .lock()
            .unwrap()
            .heads
            .iter()
            .position(|h| h.name == name)
            .unwrap_or(i as usize);
        let [r, g, b] = color(index);
        let css = gtk::CssProvider::new();
        css.load_from_data(
            format!("window {{ background-image: none; background-color: rgb({r},{g},{b}); }}")
                .as_bytes(),
        )
        .expect("valid monitor color");
        toast
            .style_context()
            .add_provider(&css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        toast.set_transient_for(Some(parent));
        toast.set_destroy_with_parent(true);
        toast.set_decorated(false);
        toast.set_accept_focus(false);
        toast.set_resizable(false);
        let p = toast.to_glib_none().0;
        // All pointers are live GTK objects; configure the role before realization.
        unsafe {
            gtk_layer_init_for_window(p);
            gtk_layer_set_monitor(p, monitor.to_glib_none().0);
            gtk_layer_set_layer(p, 3); // overlay
            gtk_layer_set_exclusive_zone(p, -1);
            for edge in [0, 2] {
                // left, top
                gtk_layer_set_anchor(p, edge, 1);
                gtk_layer_set_margin(p, edge, 20);
            }
        }
        let label = gtk::Label::new(None);
        label.set_markup(&format!(
            "<span size='49152' foreground='white' weight='bold'>{}</span>",
            glib::markup_escape_text(&name)
        ));
        label.set_margin_start(36);
        label.set_margin_end(36);
        label.set_margin_top(22);
        label.set_margin_bottom(22);
        toast.add(&label);
        toast.connect_realize(|w| {
            if let Some(surface) = w.window() {
                surface.set_pass_through(true);
            }
        });
        toast.connect_map({
            let name = name.clone();
            move |_| tracing::info!(%name,"Mapped monitor identifier")
        });
        toast.show_all();
        glib::timeout_add_local_once(std::time::Duration::from_secs(5), move || toast.close());
    }
}
