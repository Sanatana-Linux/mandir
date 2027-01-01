//! Mandir layout switcher rendered as an in-frame menu widget.
//!
//! The previous bar widget (`bar_widgets/mandir_layout.rs`) used a
//! `gtk::PopoverMenu`, which under Wayland creates its own
//! `xdg_popup` surface — visually that reads as a separate window
//! detached from the bar, not the contiguous slide-out drawer the
//! rest of mshell's menus produce. This widget is the same layout
//! list, but rendered as plain GTK content suitable to be embedded
//! in the frame's menu stack (under `MenuType::MandirLayout`), so
//! it slides out alongside the bar like Clock / Session /
//! Notifications do.
//!
//! Content: a vertical list of layout rows (icon + display name),
//! with the row matching the focused output's `layout_idx`
//! marked `.selected`. The list is sourced from `state.json` so
//! custom layout sets are honoured; a wired-in fallback covers
//! the brief cold-start window before mandir writes its first
//! state file. Clicking a row dispatches `setlayoutindex <idx>`
//! on mandir's socket (what `mctl layout <idx>` sends — the dispatch path that actually flips the focused output's
//! layout) and emits `CloseMenu` so the drawer collapses.

use futures::StreamExt;
use mshell_mandir_client::read_state_json;
use mshell_services::mandir_service;
use relm4::{
    Component, ComponentParts, ComponentSender, gtk, gtk::gdk, gtk::glib, gtk::prelude::*,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

pub(crate) struct MandirLayoutMenuWidgetModel {
    /// Connector name of the output whose frame owns this menu.
    monitor: String,
    /// Bare button refs so a layout change can flip CSS classes by
    /// index without walking the GTK widget tree.
    buttons: Rc<RefCell<Vec<gtk::Button>>>,
    /// `buttons[i]`'s canonical layout index (its position in
    /// `state.layouts` — what `mctl layout <N>` wants). Rows are
    /// displayed in `circle_layout` order, so a row's screen position
    /// no longer equals its layout index.
    row_canonical: Vec<usize>,
    /// Last-seen active layout index, so a change only re-renders
    /// when the value actually differs.
    last_active: Option<usize>,
    /// Row index currently held by the keyboard focus-walk. Tracked
    /// in the model (not GTK) so Tab / Ctrl+N wrap deterministically
    /// even when no row has grabbed focus yet — same scheme as the
    /// session menu.
    focused: usize,
}

#[derive(Debug)]
pub(crate) enum MandirLayoutMenuWidgetInput {
    /// Set the layout on the focused output (`dispatch setlayoutindex <idx>`),
    /// where `idx` is the *canonical* layout index (`state.layouts`
    /// position), not the row's on-screen position. Triggered by a
    /// row click.
    Activate(usize),
    /// Move keyboard focus to the next row (Tab / Down / Ctrl+N /
    /// Ctrl+J), wrapping at the end.
    FocusNext,
    /// Move keyboard focus to the previous row (Shift+Tab / Up /
    /// Ctrl+P / Ctrl+K), wrapping at the start.
    FocusPrev,
    /// The host menu was revealed / hidden. On reveal we grab keyboard
    /// focus onto a row so the focus-walk controller starts receiving
    /// Tab / Ctrl+N — without a focused descendant the root controller
    /// stays dormant. Mirrors the session menu.
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum MandirLayoutMenuWidgetOutput {
    /// Tell the host menu to collapse — fired after a successful
    /// row click so the user gets a clean "tap and the menu
    /// closes" UX.
    CloseMenu,
}

#[derive(Debug)]
pub(crate) enum MandirLayoutMenuWidgetCommandOutput {
    /// mandir pushed a new active layout index for the focused output —
    /// refresh the `.selected` class on each row.
    LayoutChanged(Option<usize>),
}

pub(crate) struct MandirLayoutMenuWidgetInit {
    /// Connector name of the output whose frame owns this menu.
    pub(crate) monitor: String,
}

#[relm4::component(pub(crate))]
impl Component for MandirLayoutMenuWidgetModel {
    type CommandOutput = MandirLayoutMenuWidgetCommandOutput;
    type Input = MandirLayoutMenuWidgetInput;
    type Output = MandirLayoutMenuWidgetOutput;
    type Init = MandirLayoutMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "mandir-layout-menu-widget",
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
                    set_icon_name: Some("layout-symbolic"),
                },
                gtk::Label {
                    add_css_class: "panel-title",
                    set_label: "Layout",
                    set_halign: gtk::Align::Start,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,
                },
                // Circular header action (§12): put the master/stack split
                // back to its configured value (`resetmfact`). Stays open so
                // the result is visible behind the menu.
                #[name = "reset_split"]
                gtk::Button {
                    add_css_class: "panel-action-btn",
                    set_valign: gtk::Align::Center,
                    set_icon_name: "view-refresh-symbolic",
                    set_tooltip_text: Some("Reset split ratio (master factor back to its configured value)"),
                    connect_clicked => move |_| {
                        mshell_mandir_client::ctl::dispatch_detached("resetmfact", &[]);
                    },
                },
            },

            #[name = "row_box"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 4,
                add_css_class: "mandir-layout-menu-widget-rows",
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let monitor = params.monitor.clone();
        let watch_monitor = monitor.clone();
        let buttons_cell: Rc<RefCell<Vec<gtk::Button>>> = Rc::new(RefCell::new(Vec::new()));

        // Build the row list from state.json so user-customised
        // layout vectors are honoured, ordered by the compositor's
        // `circle_layout` so the menu matches the layout-cycle
        // keybind. Falls back to the wired-in default list (canonical
        // order) when mandir hasn't answered `get state` yet —
        // transient on cold session start.
        let (layout_names, circle) = read_state_json()
            .map(|s| (s.layouts, s.circle_layouts))
            .filter(|(v, _)| !v.is_empty())
            .unwrap_or_else(|| (default_layout_names(), Vec::new()));
        let ordered = ordered_layouts(&layout_names, &circle);

        let widgets = view_output!();
        mshell_common::a11y::name(&widgets.reset_split, "Reset split ratio");

        let mut button_vec: Vec<gtk::Button> = Vec::with_capacity(ordered.len());
        let mut row_canonical: Vec<usize> = Vec::with_capacity(ordered.len());
        for (name, canonical_idx) in &ordered {
            let pretty = pretty_layout_name(name);
            let icon_name = icon_for_layout(name);
            let row = gtk::Box::builder()
                .orientation(gtk::Orientation::Horizontal)
                .spacing(12)
                .build();
            let icon = gtk::Image::from_icon_name(icon_name);
            icon.add_css_class("mandir-layout-menu-icon");
            row.append(&icon);
            let label = gtk::Label::new(Some(&pretty));
            label.add_css_class("mandir-layout-menu-label");
            label.set_xalign(0.0);
            label.set_hexpand(true);
            row.append(&label);

            let btn = gtk::Button::builder()
                .child(&row)
                .css_classes(["mandir-layout-menu-row"])
                .build();
            let s = sender.clone();
            let ci = *canonical_idx;
            btn.connect_clicked(move |_| {
                s.input(MandirLayoutMenuWidgetInput::Activate(ci));
            });
            widgets.row_box.append(&btn);
            button_vec.push(btn);
            row_canonical.push(*canonical_idx);
        }
        *buttons_cell.borrow_mut() = button_vec;

        // Initial highlight from this output's layout, then follow mandir's
        // pushed state: no timer, so a closed menu does no work (it only
        // reacts when the layout actually changes). The watch is
        // change-only, so subscribe first, then re-prime once.
        let initial = active_layout_idx(&monitor);
        apply_active_class(&buttons_cell.borrow(), &row_canonical, initial);
        sender.command(move |out, shutdown| async move {
            let mut stream = mandir_service().monitor_layouts.watch();
            let _ = out.send(MandirLayoutMenuWidgetCommandOutput::LayoutChanged(
                active_layout_idx(&watch_monitor),
            ));
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    next = stream.next() => match next {
                        Some(_) => {
                            let _ = out.send(MandirLayoutMenuWidgetCommandOutput::LayoutChanged(
                                active_layout_idx(&watch_monitor),
                            ));
                        }
                        None => break,
                    },
                }
            }
        });

        // Keyboard focus-walk (Tab / Shift+Tab, the arrow keys, Ctrl+N /
        // Ctrl+P, Ctrl+J / Ctrl+K) — via a Capture-phase ShortcutController,
        // the same mechanism the session menu uses for its number keys. An
        // EventControllerKey only fires while a *descendant* of its widget
        // holds keyboard focus; on a freshly-revealed layer-shell menu that
        // grab is fragile (focus can sit on the menu's ScrolledWindow instead
        // of a row), leaving the controller dormant. A ShortcutController's
        // KeyvalTrigger instead fires as long as the layer *surface* holds
        // keyboard focus — which `sync_keyboard_mode` guarantees (Exclusive)
        // while any menu is revealed — so it doesn't depend on the grab
        // landing. Capture phase so Tab preempts GTK's built-in focus-move.
        {
            let nav = |key: gdk::Key, mods: gdk::ModifierType, next: bool| {
                let s = sender.clone();
                gtk::Shortcut::builder()
                    .trigger(&gtk::KeyvalTrigger::new(key, mods))
                    .action(&gtk::CallbackAction::new(move |_, _| {
                        s.input(if next {
                            MandirLayoutMenuWidgetInput::FocusNext
                        } else {
                            MandirLayoutMenuWidgetInput::FocusPrev
                        });
                        glib::Propagation::Stop
                    }))
                    .build()
            };
            let sc = gtk::ShortcutController::new();
            sc.set_scope(gtk::ShortcutScope::Local);
            sc.set_propagation_phase(gtk::PropagationPhase::Capture);
            let e = gdk::ModifierType::empty();
            let ctrl = gdk::ModifierType::CONTROL_MASK;
            let shift = gdk::ModifierType::SHIFT_MASK;
            sc.add_shortcut(nav(gdk::Key::Tab, e, true));
            sc.add_shortcut(nav(gdk::Key::Down, e, true));
            sc.add_shortcut(nav(gdk::Key::n, ctrl, true));
            sc.add_shortcut(nav(gdk::Key::j, ctrl, true));
            sc.add_shortcut(nav(gdk::Key::ISO_Left_Tab, e, false));
            sc.add_shortcut(nav(gdk::Key::ISO_Left_Tab, shift, false));
            sc.add_shortcut(nav(gdk::Key::Tab, shift, false));
            sc.add_shortcut(nav(gdk::Key::Up, e, false));
            sc.add_shortcut(nav(gdk::Key::p, ctrl, false));
            sc.add_shortcut(nav(gdk::Key::k, ctrl, false));
            root.add_controller(sc);
        }

        let model = MandirLayoutMenuWidgetModel {
            monitor,
            buttons: buttons_cell,
            row_canonical,
            last_active: initial,
            focused: 0,
        };

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            MandirLayoutMenuWidgetInput::Activate(idx) => {
                // `idx` is the canonical layout index — what `mctl
                // layout` wants, and what mandir's state push reports back.
                // Optimistic highlight: paint the matching row selected
                // immediately so the click feels snappy. The next state
                // push reconciles if mandir rejects the dispatch.
                self.last_active = Some(idx);
                apply_active_class(&self.buttons.borrow(), &self.row_canonical, Some(idx));
                let idx_s = idx.to_string();
                if self.monitor.trim().is_empty() {
                    mshell_mandir_client::ctl::dispatch_detached("setlayoutindex", &[&idx_s]);
                } else {
                    mshell_mandir_client::ctl::dispatch_detached(
                        "setlayoutindexon",
                        &[&self.monitor, &idx_s],
                    );
                }
                let _ = sender.output(MandirLayoutMenuWidgetOutput::CloseMenu);
            }
            MandirLayoutMenuWidgetInput::FocusNext => {
                let buttons = self.buttons.borrow();
                if !buttons.is_empty() {
                    self.focused = (self.focused + 1) % buttons.len();
                    buttons[self.focused].grab_focus();
                }
            }
            MandirLayoutMenuWidgetInput::FocusPrev => {
                let buttons = self.buttons.borrow();
                if !buttons.is_empty() {
                    self.focused = (self.focused + buttons.len() - 1) % buttons.len();
                    buttons[self.focused].grab_focus();
                }
            }
            MandirLayoutMenuWidgetInput::ParentRevealChanged(revealed) => {
                if revealed {
                    self.focused = 0;
                    // The layer-shell surface only takes keyboard focus after
                    // the frame's `sync_keyboard_mode` debounce; grabbing a row
                    // synchronously here sets the window focus pointer but it
                    // doesn't stick. Re-grab once the surface is actually
                    // keyboard-focused so a row shows the focus ring and Enter
                    // activates it (the ShortcutController above handles the
                    // walk regardless). Mirrors the session menu.
                    if let Some(first) = self.buttons.borrow().first().cloned() {
                        glib::timeout_add_local_once(Duration::from_millis(160), move || {
                            first.grab_focus();
                        });
                    }
                }
            }
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            MandirLayoutMenuWidgetCommandOutput::LayoutChanged(idx) => {
                if self.last_active != idx {
                    self.last_active = idx;
                    apply_active_class(&self.buttons.borrow(), &self.row_canonical, idx);
                }
            }
        }
    }
}

/// This output's canonical layout index, from the service snapshot.
/// `None` before the first state frame or mid-reload.
fn active_layout_idx(monitor: &str) -> Option<usize> {
    let service = mandir_service();
    let map = service.monitor_layouts.get();
    if let Some(layout) = map.get(monitor) {
        return Some(layout.idx);
    }
    if monitor.trim().is_empty() {
        return service.active_layout.get().map(|l| l.idx);
    }
    None
}

/// Highlight the row whose *canonical* layout index matches `active`.
/// Rows are shown in `circle_layout` order, so `row_canonical[i]` — not
/// `i` — is the layout each row stands for.
fn apply_active_class(buttons: &[gtk::Button], row_canonical: &[usize], active: Option<usize>) {
    for (i, button) in buttons.iter().enumerate() {
        if active.is_some() && row_canonical.get(i).copied() == active {
            button.add_css_class("selected");
        } else {
            button.remove_css_class("selected");
        }
    }
}

/// Row order for the menu: `circle_layout` order first — each layout name
/// paired with its canonical index in `layouts` (the number `mctl layout
/// <N>` expects) — then any layout not named in `circle_layout`, in
/// canonical order. An empty `circle` (the knob unset) leaves the
/// canonical order untouched. A `circle` entry naming a layout that
/// doesn't exist is skipped.
fn ordered_layouts(layouts: &[String], circle: &[String]) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::with_capacity(layouts.len());
    let mut placed = vec![false; layouts.len()];
    for name in circle {
        if let Some(idx) = layouts.iter().position(|l| l == name)
            && !placed[idx]
        {
            placed[idx] = true;
            out.push((layouts[idx].clone(), idx));
        }
    }
    for (idx, name) in layouts.iter().enumerate() {
        if !placed[idx] {
            out.push((name.clone(), idx));
        }
    }
    out
}

/// Wired-in fallback for when `read_state_json()` returns `None`
/// (mandir not running yet, IPC socket transient). Mirrors the
/// list used by the bar-widget popover variant.
fn default_layout_names() -> Vec<String> {
    [
        "mstab",
        "mstab_inverse",
        "scroller",
        "mstab_top",
        "mstab_bottom",
        "tile",
        "right_tile",
        "top_tile",
        "bottom_tile",
        "deck",
        "deck_right",
        "deck_top",
        "deck_bottom",
        "center_tile",
        "centerwork_h",
        "tgmix",
        "tgmix_right",
        "tgmix_top",
        "tgmix_bottom",
        "scroller_vertical",
        "grid",
        "grid_columns",
        "dwindle",
        "dwindle_r90",
        "dwindle_r180",
        "dwindle_r270",
        "dwindle_mx",
        "dwindle_my",
        "dwindle_md",
        "dwindle_ma",
        "thrizen",
        "thrizen_rows",
        "termfair",
        "termfair_columns",
        "equalarea",
        "equalarea_r90",
        "equalarea_r180",
        "equalarea_r270",
        "equalarea_mx",
        "equalarea_my",
        "equalarea_md",
        "equalarea_ma",
        "spiral",
        "spiral_r90",
        "spiral_r180",
        "spiral_r270",
        "spiral_mx",
        "spiral_my",
        "spiral_md",
        "spiral_ma",
        "cascade",
        "cascade_down_left",
        "cascade_up_right",
        "cascade_up_left",
        "cascade_tile",
        "cascade_tile_right",
        "cascade_tile_top",
        "cascade_tile_bottom",
        "vstack",
        "hstack",
        "monocle",
        "floating",
        "mosaic",
        "mosaic_columns",
        "corner_tl",
        "corner_tr",
        "corner_bl",
        "corner_br",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

fn pretty_layout_name(id: &str) -> String {
    title_case_snake(id)
}

fn title_case_snake(s: &str) -> String {
    s.split('_')
        .map(|chunk| {
            let mut chars = chunk.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Per-layout icon hint. `view-list-symbolic` is the generic
/// fallback for layouts whose dedicated icon hasn't been
/// packaged in MandirMaterial / Adwaita.
fn icon_for_layout(id: &str) -> &'static str {
    match id {
        "tile" => "layout-tile-symbolic",
        "scroller" => "layout-scrolling-symbolic",
        "grid" => "layout-grid-symbolic",
        "monocle" => "layout-monocle-symbolic",
        "deck" => "layout-deck-symbolic",
        "center_tile" => "layout-center-symbolic",
        "right_tile" => "layout-right-symbolic",
        "tgmix" => "layout-mix-symbolic",
        "dwindle" => "layout-dwindle-symbolic",
        // No dedicated icon packaged for "floating" or "mosaic" yet —
        // both fall through to the generic fallback above.
        _ => "view-list-symbolic",
    }
}

#[cfg(test)]
mod tests {
    use super::ordered_layouts;

    fn v(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn empty_circle_keeps_canonical_order() {
        let layouts = v(&["tile", "scroller", "grid"]);
        assert_eq!(
            ordered_layouts(&layouts, &[]),
            vec![
                ("tile".into(), 0),
                ("scroller".into(), 1),
                ("grid".into(), 2)
            ]
        );
    }

    #[test]
    fn circle_order_wins_and_carries_the_canonical_index() {
        let layouts = v(&["tile", "scroller", "grid", "monocle"]);
        let circle = v(&["grid", "tile", "monocle", "scroller"]);
        assert_eq!(
            ordered_layouts(&layouts, &circle),
            vec![
                ("grid".into(), 2),
                ("tile".into(), 0),
                ("monocle".into(), 3),
                ("scroller".into(), 1),
            ]
        );
    }

    #[test]
    fn layouts_missing_from_circle_are_appended_in_canonical_order() {
        let layouts = v(&["tile", "scroller", "grid", "monocle", "deck"]);
        let circle = v(&["deck", "tile"]);
        assert_eq!(
            ordered_layouts(&layouts, &circle),
            vec![
                ("deck".into(), 4),
                ("tile".into(), 0),
                ("scroller".into(), 1),
                ("grid".into(), 2),
                ("monocle".into(), 3),
            ]
        );
    }

    #[test]
    fn unknown_or_duplicate_circle_entries_are_ignored() {
        let layouts = v(&["tile", "scroller"]);
        let circle = v(&["bogus", "scroller", "scroller", "tile"]);
        assert_eq!(
            ordered_layouts(&layouts, &circle),
            vec![("scroller".into(), 1), ("tile".into(), 0)]
        );
    }
}
