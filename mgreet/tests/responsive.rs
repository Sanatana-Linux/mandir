//! The greeter's stylesheet must genuinely respond to the window's scale
//! bucket, not just carry a class name: GTK's custom properties + calc() do
//! the arithmetic, so measure the rendered clock at 100% and 150%.
//!
//! One `#[test]` initialises GTK (see `avatar_size.rs` for why libtest's
//! per-test threads cannot both call `gtk::init`).

use gtk::prelude::*;
use gtk4 as gtk;

const STYLE_CSS: &str = include_str!(concat!(env!("OUT_DIR"), "/style.css"));

fn clock_height(scale_class: Option<&str>) -> i32 {
    let window = gtk::Window::new();
    window.add_css_class("mgreet-root");
    if let Some(class) = scale_class {
        window.add_css_class(class);
    }
    let clock = gtk::Label::new(Some("12:34"));
    clock.add_css_class("mgreet-clock");
    window.set_child(Some(&clock));
    window.set_visible(true);
    let height = clock.measure(gtk::Orientation::Vertical, -1).1;
    window.close();
    height
}

#[test]
fn the_clock_grows_with_the_scale_bucket() {
    if gtk::init().is_err() {
        return; // headless CI: no display to measure
    }
    let provider = gtk::CssProvider::new();
    provider.load_from_string(STYLE_CSS);
    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().expect("a display"),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let base = clock_height(None);
    let large = clock_height(Some("mgreet-scale-150"));
    assert!(
        large > base,
        "150% must render a larger clock than the 100% default: {base} vs {large}"
    );
}
