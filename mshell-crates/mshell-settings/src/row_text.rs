//! The title + help label pair Settings rows share.

use relm4::gtk;
use relm4::gtk::prelude::{BoxExt, WidgetExt};

/// A vertical title / help pair for an `action-row`.
pub(crate) fn row_text(title: &str, help: &str) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Vertical, 0);
    b.set_valign(gtk::Align::Center);
    b.set_hexpand(true);
    let t = gtk::Label::new(Some(title));
    t.add_css_class("label-medium-bold");
    t.set_halign(gtk::Align::Start);
    b.append(&t);
    let h = gtk::Label::new(Some(help));
    h.add_css_class("label-small");
    h.set_halign(gtk::Align::Start);
    h.set_xalign(0.0);
    h.set_wrap(true);
    h.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
    b.append(&h);
    b
}
