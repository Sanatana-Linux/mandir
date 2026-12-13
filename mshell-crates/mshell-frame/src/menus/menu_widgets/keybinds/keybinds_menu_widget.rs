//! Keybind cheatsheet menu — the panel content for
//! `MenuType::Keybinds`. Renders the shortcuts parsed from
//! `config.conf` (see [`crate::keybinds`]) as a *paged* helper in
//! the style of awesomewm's `hotkeys_popup`: one category section
//! per page, paged with Page_Up/Page_Down or the footer's Prev/Next
//! buttons (Mod4+F1). Typing in the filter switches to an
//! all-sections search view; clearing it returns to the paged view.
//! Re-parsed each time the panel opens.

use crate::keybinds::{self, Keybind, Section};
use relm4::gtk::prelude::{
    BoxExt, ButtonExt, EditableExt, EntryExt, EventControllerExt, OrientableExt, WidgetExt,
};
use relm4::{gtk, Component, ComponentParts, ComponentSender};

pub(crate) struct KeybindsMenuWidgetModel {
    sections: Vec<Section>,
    content: gtk::Box,
    /// Current page (index into `sections`); ignored while filtering.
    page: usize,
    /// Current filter text (empty = paged view).
    filter: String,
    page_label: gtk::Label,
    prev_button: gtk::Button,
    next_button: gtk::Button,
}

#[derive(Debug)]
pub(crate) enum KeybindsMenuWidgetInput {
    /// Filter text changed.
    Search(String),
    /// Show the previous category page.
    PrevPage,
    /// Show the next category page.
    NextPage,
}

#[derive(Debug)]
pub(crate) enum KeybindsMenuWidgetOutput {}

pub(crate) struct KeybindsMenuWidgetInit {}

#[relm4::component(pub(crate))]
impl Component for KeybindsMenuWidgetModel {
    type CommandOutput = ();
    type Input = KeybindsMenuWidgetInput;
    type Output = KeybindsMenuWidgetOutput;
    type Init = KeybindsMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "keybinds-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,

            // ── §12 panel header ──
            gtk::Box {
                add_css_class: "panel-header",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 12,
                gtk::Image {
                    add_css_class: "panel-header-icon",
                    set_valign: gtk::Align::Center,
                    set_icon_name: Some("input-keyboard-symbolic"),
                },
                gtk::Label {
                    add_css_class: "panel-title",
                    set_halign: gtk::Align::Start,
                    set_hexpand: true,
                    set_label: "Keyboard Shortcuts",
                },
            },

            #[name = "search_entry"]
            gtk::Entry {
                add_css_class: mshell_common::autofocus::CLASS,
                add_css_class: "keybinds-search",
                set_placeholder_text: Some("Filter shortcuts…"),
                connect_changed[sender] => move |e| {
                    sender.input(KeybindsMenuWidgetInput::Search(e.text().to_string()));
                },
            },

            // The list is appended directly to the menu's own
            // ScrolledWindow (see `MenuModel`), which clamps the
            // viewport at `keybinds_menu.maximum_height` and scrolls.
            // An inner ScrolledWindow here would pin a constant
            // natural height (so the outer `propagate_natural_height`
            // never saw the real list size — the height setting did
            // nothing) and would also swallow scroll-wheel events.
            #[local_ref]
            content -> gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 4,
            },

            // ── Pager footer (awesome hotkeys_popup page strip) ──
            gtk::Box {
                add_css_class: "keybinds-pager",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 8,

                #[name = "prev_button"]
                gtk::Button {
                    set_label: "‹ Prev",
                    connect_clicked[sender] => move |_| {
                        sender.input(KeybindsMenuWidgetInput::PrevPage);
                    },
                },
                #[name = "page_label"]
                gtk::Label {
                    add_css_class: "keybinds-page-label",
                    set_hexpand: true,
                    set_label: "",
                },
                #[name = "next_button"]
                gtk::Button {
                    set_label: "Next ›",
                    connect_clicked[sender] => move |_| {
                        sender.input(KeybindsMenuWidgetInput::NextPage);
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let sections = keybinds::load_sections();
        let widgets = view_output!();

        let model = KeybindsMenuWidgetModel {
            sections,
            content: content.clone(),
            page: 0,
            filter: String::new(),
            page_label: widgets.page_label.clone(),
            prev_button: widgets.prev_button.clone(),
            next_button: widgets.next_button.clone(),
        };

        // Page_Up/Page_Down page through the categories even while
        // the search entry holds focus (capture phase, ahead of the
        // entry; the entry has no use for these keys).
        let pager_keys = gtk::EventControllerKey::new();
        pager_keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let pager_sender = sender.clone();
        pager_keys.connect_key_pressed(move |_, key, _, _| {
            use gtk::gdk::Key;
            match key {
                Key::Page_Down | Key::KP_Page_Down => {
                    pager_sender.input(KeybindsMenuWidgetInput::NextPage);
                    gtk::glib::Propagation::Stop
                }
                Key::Page_Up | Key::KP_Page_Up => {
                    pager_sender.input(KeybindsMenuWidgetInput::PrevPage);
                    gtk::glib::Propagation::Stop
                }
                _ => gtk::glib::Propagation::Proceed,
            }
        });
        root.add_controller(pager_keys);

        rebuild(
            &model.content,
            &model.sections,
            "",
            0,
            &model.page_label,
            &model.prev_button,
            &model.next_button,
        );

        // The filter is focused on open by the frame
        // (`mshell_common::autofocus`) — not on `map`, which also fires when
        // the frame remaps for another menu and would steal its focus.

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            KeybindsMenuWidgetInput::Search(term) => {
                self.filter = term;
                self.page = 0;
            }
            KeybindsMenuWidgetInput::PrevPage => {
                if self.filter.trim().is_empty() {
                    self.page = self.page.saturating_sub(1);
                }
            }
            KeybindsMenuWidgetInput::NextPage => {
                if self.filter.trim().is_empty() {
                    let last = self.sections.len().saturating_sub(1);
                    self.page = (self.page + 1).min(last);
                }
            }
        }
        rebuild(
            &self.content,
            &self.sections,
            &self.filter,
            self.page,
            &self.page_label,
            &self.prev_button,
            &self.next_button,
        );
    }
}

/// (Re)build the list for the current view: with no filter, only
/// the current category *page* (`sections[page]`, awesome-style);
/// with a filter, every section's matching binds (search view).
/// Also refreshes the pager footer (label + button sensitivity).
fn rebuild(
    container: &gtk::Box,
    sections: &[Section],
    filter: &str,
    page: usize,
    page_label: &gtk::Label,
    prev_button: &gtk::Button,
    next_button: &gtk::Button,
) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
    let needle = filter.trim().to_ascii_lowercase();
    let mut any = false;

    if needle.is_empty() {
        match sections.get(page) {
            Some(section) => {
                append_section(container, section, &[]);
                any = true;
                page_label.set_label(&format!(
                    "{} · Page {} of {}",
                    section.title,
                    page + 1,
                    sections.len()
                ));
                prev_button.set_sensitive(page > 0);
                next_button.set_sensitive(page + 1 < sections.len());
            }
            None => {
                page_label.set_label("No keybindings found");
                prev_button.set_sensitive(false);
                next_button.set_sensitive(false);
            }
        }
        if !any {
            append_empty(container, true);
        }
        return;
    }

    page_label.set_label("Search results");
    prev_button.set_sensitive(false);
    next_button.set_sensitive(false);

    for section in sections {
        let matches: Vec<&Keybind> = section
            .binds
            .iter()
            .filter(|b| matches_filter(b, &needle))
            .collect();
        if matches.is_empty() {
            continue;
        }
        any = true;
        append_section(container, section, &matches);
    }

    if !any {
        append_empty(container, false);
    }
}

/// Append one section (header + rows) to the list. An empty
/// `only` slice means "every bind in the section" (paged view);
/// otherwise exactly those binds (search view).
fn append_section(container: &gtk::Box, section: &Section, only: &[&Keybind]) {
    let header = gtk::Label::new(Some(section.title));
    header.add_css_class("keybinds-section-label");
    header.set_halign(gtk::Align::Start);
    header.set_xalign(0.0);
    container.append(&header);

    if only.is_empty() {
        for kb in &section.binds {
            container.append(&make_row(kb));
        }
    } else {
        for kb in only {
            container.append(&make_row(kb));
        }
    }
}

fn append_empty(container: &gtk::Box, paged: bool) {
    let empty = gtk::Label::new(Some(if paged {
        "No keybindings found in config.conf"
    } else {
        "No matching shortcuts"
    }));
    empty.add_css_class("label-small");
    empty.set_halign(gtk::Align::Start);
    container.append(&empty);
}

fn matches_filter(b: &Keybind, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    b.desc.to_ascii_lowercase().contains(needle)
        || b.key.to_ascii_lowercase().contains(needle)
        || b.mods
            .iter()
            .any(|m| m.to_ascii_lowercase().contains(needle))
}

/// One shortcut row: key-combo cluster + description.
fn make_row(kb: &Keybind) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    row.add_css_class("keybinds-row");

    let combo = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    combo.add_css_class("keybinds-combo");
    combo.set_halign(gtk::Align::Start);
    for m in &kb.mods {
        combo.append(&mod_chip(m));
    }
    if !kb.key.is_empty() {
        combo.append(&key_chip(&kb.key));
    }
    row.append(&combo);

    let desc = gtk::Label::new(Some(&kb.desc));
    desc.add_css_class("keybinds-desc");
    desc.set_hexpand(true);
    desc.set_halign(gtk::Align::End);
    desc.set_xalign(1.0);
    desc.set_wrap(true);
    desc.set_ellipsize(gtk::pango::EllipsizeMode::End);
    row.append(&desc);

    row
}

/// A modifier chip, coloured per modifier via a CSS class.
fn mod_chip(name: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(name));
    let cls = match name {
        "Super" => "mod-super",
        "Ctrl" => "mod-ctrl",
        "Shift" => "mod-shift",
        "Alt" => "mod-alt",
        _ => "mod-other",
    };
    l.set_css_classes(&["keybind-chip", "keybind-mod", cls]);
    l
}

/// The trigger-key chip.
fn key_chip(key: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(key));
    l.set_css_classes(&["keybind-chip", "keybind-key"]);
    l
}
