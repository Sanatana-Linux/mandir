//! The one dashboard card: title INSIDE the card (icon + SemiBold caption
//! + dim trailing meta), the same `--card-*` tokens everywhere, and — for
//! cards that lead somewhere — a chevron button (keyboard / a11y) plus a
//! click anywhere on the card that isn't a control of its own.

use relm4::gtk;
use relm4::gtk::prelude::{BoxExt, WidgetExt};

/// The one gap of the dashboard (`--space-2`): between cards, between
/// card rows and between tiles — every tab uses this and nothing else.
pub(crate) const GAP: i32 = 8;

pub(crate) struct Card {
    pub(crate) root: gtk::Box,
    pub(crate) meta: gtk::Label,
    pub(crate) body: gtk::Box,
}

impl Card {
    /// A card titled `title` with a leading symbolic `icon`.
    pub(crate) fn new(icon: &str, title: &str) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
        root.add_css_class("mdash-card");
        root.set_hexpand(true);
        // Cards keep their natural height; Today gives both pages equal width.
        root.set_vexpand(false);

        let header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        header.add_css_class("mdash-card-header");
        let image = gtk::Image::from_icon_name(icon);
        image.add_css_class("mdash-card-icon");
        header.append(&image);
        let label = gtk::Label::new(Some(title));
        label.add_css_class("mdash-card-title");
        label.set_xalign(0.0);
        label.set_hexpand(true);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        header.append(&label);
        let meta = gtk::Label::new(None);
        meta.add_css_class("mdash-card-meta");
        meta.set_xalign(1.0);
        meta.set_ellipsize(gtk::pango::EllipsizeMode::End);
        meta.set_visible(false);
        header.append(&meta);
        root.append(&header);

        let body = gtk::Box::new(gtk::Orientation::Vertical, 6);
        body.add_css_class("mdash-card-body");
        root.append(&body);

        Self { root, meta, body }
    }

    /// Trailing metadata in the header ("Istanbul", "3 running").
    pub(crate) fn set_meta(&self, text: &str) {
        self.meta.set_label(text);
        self.meta.set_visible(!text.is_empty());
    }
}

/// A dim, centred one-line unavailable state.
pub(crate) fn empty_label(text: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.add_css_class("mdash-empty");
    l.set_wrap(true);
    l.set_justify(gtk::Justification::Center);
    l.set_valign(gtk::Align::Center);
    l
}
