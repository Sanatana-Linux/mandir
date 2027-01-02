//! Per-workspace pill button for the bar's workspace switcher row.
//!
//! Each pill is a `gtk::Button` showing a Font Awesome number icon for
//! workspaces 1–5 (or the 1-indexed number for other workspaces), the
//! configured glyph for its state
//! (`bars.widgets.workspace_switcher.glyph_*`), or — with `minimap` on and windows
//! on the workspace — a tiny proportional map of those windows. The workspace is in
//! exactly one [`TagState`] (focused > urgent > occupied > empty), carried
//! as CSS classes:
//!
//!   * `.workspace-active`        — the active workspace: a filled capsule.
//!   * `.workspace-urgent`        — a visible window on the workspace wants attention:
//!     a filled capsule (unless focused).
//!   * `.workspace-has-windows`   — at least one window: the digit is tinted.
//!   * `.workspace-accent-<role>` — the theme role of the current state
//!     (`accent_*`; primary / error / primary by default), so the
//!     stylesheet picks the matugen var and the pill never hard-codes a
//!     colour.
//!
//! An empty, inactive workspace has no state class: a dim digit.
//!
//! The pill hides itself when the display mode (`display`) leaves its tag
//! out ([`super::workspace_switcher::shown_tags`]). Everything is reactive: the
//! tag's window count, urgency and minimap, the service's tag masks, and
//! the config store.
//!
//! Click sends a global workspace switch directly on mandir's IPC socket;
//! the owning monitor selects which previous-workspace history applies.
//! (`mshell_mandir_client::ctl`), so each monitor's bar switches its own
//! output's tagset.

use crate::bars::bar_widgets::workspace_switcher::{monitor_tag_state, shown_tags};
use futures::StreamExt;
use mshell_config::config_manager::config_manager;
use mshell_config::schema::config::{
    BarWidgetsStoreFields, BarsStoreFields, ConfigStoreFields, WorkspaceSwitcherConfig,
};
use mshell_mandir_client::indicators::{MonitorTag, MonitorTags, TagMasks};
use mshell_mandir_client::minimap::TagMinimap;
use mshell_services::mandir_service;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::{ButtonExt, FixedExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use tracing::warn;

/// Height of a tag minimap in px; its width follows the tag's aspect.
const MINIMAP_HEIGHT: f32 = 14.0;
/// Narrowest / widest a minimap gets (a very wide scroller strip is
/// squeezed rather than stretching the row).
const MINIMAP_MIN_WIDTH: f32 = 14.0;
const MINIMAP_MAX_WIDTH: f32 = 44.0;

/// The one state a workspace pill shows, by precedence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TagState {
    Focused,
    Urgent,
    Occupied,
    Empty,
}

pub(crate) fn tag_state(is_active: bool, urgent: bool, windows: u16) -> TagState {
    if is_active {
        TagState::Focused
    } else if urgent {
        TagState::Urgent
    } else if windows > 0 {
        TagState::Occupied
    } else {
        TagState::Empty
    }
}

/// The pill's text: the state's glyph, or the workspace number when it has none.
pub(crate) fn tag_label(cfg: &WorkspaceSwitcherConfig, state: TagState, id: i64) -> String {
    let glyph = match state {
        TagState::Focused => &cfg.glyph_focused,
        TagState::Urgent => &cfg.glyph_urgent,
        TagState::Occupied => &cfg.glyph_occupied,
        TagState::Empty => &cfg.glyph_empty,
    }
    .trim();
    if glyph.is_empty() {
        id.to_string()
    } else {
        glyph.to_string()
    }
}

/// Use Font Awesome's solid number glyphs for default labels on workspaces 1–5.
pub(crate) fn uses_font_awesome_number(
    cfg: &WorkspaceSwitcherConfig,
    state: TagState,
    id: i64,
) -> bool {
    (1..=5).contains(&id) && tag_label(cfg, state, id) == id.to_string()
}

/// Compose the CSS class list for the pill button. Each `Vec` slot is
/// **one** class name: GTK4's `set_css_classes(&[&str])` adds each entry
/// verbatim, so a space-joined `"workspace-pill workspace-active"` would become a
/// single bogus token and silently match nothing.
pub(crate) fn tag_classes(
    cfg: &WorkspaceSwitcherConfig,
    state: TagState,
    windows: u16,
    minimap: bool,
) -> Vec<&'static str> {
    let mut classes = vec!["workspace-pill"];
    let accent = match state {
        TagState::Focused => {
            classes.push("workspace-active");
            Some(cfg.accent_focused)
        }
        TagState::Urgent => {
            classes.push("workspace-urgent");
            Some(cfg.accent_urgent)
        }
        TagState::Occupied => Some(cfg.accent_occupied),
        TagState::Empty => None,
    };
    if windows > 0 {
        classes.push("workspace-has-windows");
    }
    if let Some(accent) = accent {
        classes.push(accent.css_class());
    }
    if minimap {
        classes.push("workspace-minimap");
    }
    classes
}

/// Whether the pill draws its minimap instead of the label.
fn minimap_shown(cfg: &WorkspaceSwitcherConfig, map: &TagMinimap) -> bool {
    cfg.minimap && !map.windows.is_empty()
}

/// Pixel size of a minimap with `aspect` (width / height).
pub(crate) fn minimap_size(aspect: f32) -> (i32, i32) {
    let aspect = if aspect.is_finite() && aspect > 0.0 {
        aspect
    } else {
        16.0 / 9.0
    };
    let w = (MINIMAP_HEIGHT * aspect).clamp(MINIMAP_MIN_WIDTH, MINIMAP_MAX_WIDTH);
    (w.round() as i32, MINIMAP_HEIGHT as i32)
}

/// One rect of the map in px inside a `w × h` map: at least 1 px, with a
/// 1 px gap to its right / bottom neighbour so adjacent tiles read apart.
pub(crate) fn minimap_rect(
    (x, y, rw, rh): (f32, f32, f32, f32),
    (w, h): (i32, i32),
) -> (f64, f64, i32, i32) {
    let (w, h) = (w as f32, h as f32);
    let px = |v: f32, total: f32| (v * total).round();
    let left = px(x, w);
    let top = px(y, h);
    let width = (px(x + rw, w) - left - 1.0).max(1.0);
    let height = (px(y + rh, h) - top - 1.0).max(1.0);
    (f64::from(left), f64::from(top), width as i32, height as i32)
}

#[derive(Debug)]
pub(crate) struct WorkspacePillInit {
    /// Connector name of the output this bar lives on.
    pub(crate) monitor: String,
    /// 1-based tag id (1..=32).
    pub(crate) id: i64,
}

#[derive(Debug)]
pub(crate) struct WorkspacePillModel {
    monitor: String,
    id: i64,
    is_active: bool,
    windows: u16,
    urgent: bool,
    minimap: TagMinimap,
    masks: TagMasks,
    /// Mask of this monitor's active tag(s), for the display mode.
    active: u32,
    cfg: WorkspaceSwitcherConfig,
    _effects: mshell_common::scoped_effects::EffectScope,
}

impl WorkspacePillModel {
    fn state(&self) -> TagState {
        tag_state(self.is_active, self.urgent, self.windows)
    }

    fn shown(&self) -> bool {
        let id = self.id;
        if !(1..=32).contains(&id) {
            return true;
        }
        let count = mandir_service().workspaces.get().len() as u32;
        shown_tags(self.cfg.display, self.masks, self.active, count) & (1u32 << (id - 1)) != 0
    }

    fn label(&self) -> String {
        tag_label(&self.cfg, self.state(), self.id)
    }

    fn label_classes(&self) -> Vec<&'static str> {
        if uses_font_awesome_number(&self.cfg, self.state(), self.id) {
            vec!["workspace-pill-label", "workspace-pill-fa-number"]
        } else {
            vec!["workspace-pill-label"]
        }
    }

    fn classes(&self) -> Vec<&'static str> {
        tag_classes(
            &self.cfg,
            self.state(),
            self.windows,
            minimap_shown(&self.cfg, &self.minimap),
        )
    }

    /// Adopt this monitor's tag state from the service snapshot.
    fn apply_state(&mut self, state: &MonitorTags) {
        let idx = self.id;
        let bit = if (1..=32).contains(&idx) {
            1u32 << (idx - 1)
        } else {
            0
        };
        self.is_active = bit != 0 && state.active_mask & bit != 0;
        self.active = state.active_mask;
        let tag = if idx >= 1 {
            state
                .tags
                .get((idx - 1) as usize)
                .cloned()
                .unwrap_or_default()
        } else {
            MonitorTag::default()
        };
        self.windows = tag.windows;
        self.urgent = tag.urgent;
        self.minimap = tag.minimap;
        self.masks = TagMasks {
            occupied: state.occupied_mask,
            urgent: state.urgent_mask,
        };
    }
}

#[derive(Debug)]
pub(crate) enum WorkspacePillInput {
    WorkspaceClicked,
    /// `bars.widgets.workspace_switcher` changed.
    Config(WorkspaceSwitcherConfig),
}

#[derive(Debug)]
pub(crate) enum WorkspacePillOutput {}

#[relm4::component(pub)]
impl Component for WorkspacePillModel {
    type CommandOutput = WorkspacePillCommandOutput;
    type Input = WorkspacePillInput;
    type Output = WorkspacePillOutput;
    type Init = WorkspacePillInit;

    view! {
        #[root]
        gtk::Box {
            set_hexpand: false,
            set_vexpand: false,
            #[watch]
            set_visible: model.shown(),

            #[name = "button"]
            gtk::Button {
                #[watch]
                set_css_classes: &model.classes(),
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    sender.input(WorkspacePillInput::WorkspaceClicked);
                },

                gtk::Box {
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,

                    gtk::Label {
                        #[watch]
                        set_css_classes: &model.label_classes(),
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        #[watch]
                        set_visible: !minimap_shown(&model.cfg, &model.minimap),
                        #[watch]
                        set_label: &model.label(),
                    },

                    #[name = "minimap"]
                    gtk::Fixed {
                        add_css_class: "workspace-pill-minimap",
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        set_can_target: false,
                        #[watch]
                        set_visible: minimap_shown(&model.cfg, &model.minimap),
                    },
                },
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        // This monitor's tag state, live from the service (change-only map:
        // `MonitorTags` is set only when some monitor's tag state changed).
        // The first stream item is the current map, so the pill fills in
        // without waiting for a later state push.
        let watch_monitor = params.monitor.clone();
        sender.command(move |out, shutdown| async move {
            let mut stream = mandir_service().monitor_tags.watch();
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                let msg = tokio::select! {
                    () = &mut shutdown_fut => break,
                    Some(map) = stream.next() => {
                        let state = map
                            .get(&watch_monitor)
                            .cloned()
                            .unwrap_or_default();
                        WorkspacePillCommandOutput::State(state)
                    }
                    else => break,
                };
                let _ = out.send(msg);
            }
        });

        // Settings edits apply live, without rebuilding the bar.
        let mut effects = mshell_common::scoped_effects::EffectScope::new();
        {
            let s = sender.clone();
            effects.push(move |_| {
                let cfg = config_manager()
                    .config()
                    .bars()
                    .widgets()
                    .workspace_switcher()
                    .get();
                s.input(WorkspacePillInput::Config(cfg));
            });
        }

        let initial = monitor_tag_state(&params.monitor);
        let mut model = WorkspacePillModel {
            monitor: params.monitor,
            id: params.id,
            is_active: false,
            windows: 0,
            urgent: false,
            minimap: TagMinimap::default(),
            masks: TagMasks::default(),
            active: 0,
            cfg: config_manager()
                .config()
                .bars()
                .widgets()
                .workspace_switcher()
                .get_untracked(),
            _effects: effects,
        };
        model.apply_state(&initial);

        let widgets = view_output!();
        render_minimap(&widgets.minimap, &model.minimap);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            WorkspacePillInput::Config(cfg) => self.cfg = cfg,
            WorkspacePillInput::WorkspaceClicked => {
                // Re-read global workspace state at click time: the watched
                // model can lag a just-arrived workspace update. Clicking the
                // selected workspace is a no-op here, while keyboard `view`
                // bindings retain their previous-workspace toggle behavior.
                let id = self.id;
                if !(1..=32).contains(&id) {
                    warn!(
                        id,
                        "WorkspacePill: out-of-range workspace id, skipping dispatch"
                    );
                    return;
                }
                let bit = 1u32 << (id - 1) as u32;
                if !workspace_click_dispatches(monitor_tag_state(&self.monitor).active_mask, bit) {
                    return;
                }
                let mask = (1u32 << (id - 1) as u32).to_string();
                if self.monitor.trim().is_empty() {
                    mshell_mandir_client::ctl::dispatch_detached("workspace_view", &[&mask]);
                } else {
                    mshell_mandir_client::ctl::dispatch_detached(
                        "workspace_view_on",
                        &[&self.monitor, &mask],
                    );
                }
            }
        }
        // Overriding `update_with_view` skips relm4's automatic
        // `update_view`: call it, or the `#[watch]` classes go stale (an
        // earlier version left the active pill stuck on the first tag).
        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            WorkspacePillCommandOutput::State(state) => {
                let old_minimap = self.minimap.clone();
                self.apply_state(&state);
                if self.minimap != old_minimap {
                    render_minimap(&widgets.minimap, &self.minimap);
                }
            }
        }
        self.update_view(widgets, sender);
    }
}

fn workspace_click_dispatches(active_mask: u32, bit: u32) -> bool {
    bit != 0 && active_mask & bit == 0
}

#[derive(Debug)]
pub(crate) enum WorkspacePillCommandOutput {
    State(MonitorTags),
}

/// Rebuild the minimap: one box per window (tiled first, floating on top),
/// then the screen outline when windows run past it. Colours come from the
/// `.workspace-pill-mini-*` classes in `_workspace_pill_bar_widget.scss`.
fn render_minimap(fixed: &gtk::Fixed, map: &TagMinimap) {
    while let Some(child) = fixed.first_child() {
        fixed.remove(&child);
    }
    let size = minimap_size(map.aspect);
    fixed.set_size_request(size.0, size.1);
    for w in &map.windows {
        let (x, y, width, height) = minimap_rect((w.x, w.y, w.w, w.h), size);
        let tile = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        tile.add_css_class("workspace-pill-mini-win");
        if w.floating {
            tile.add_css_class("floating");
        }
        if w.urgent {
            tile.add_css_class("urgent");
        }
        if w.focused {
            tile.add_css_class("focused");
        }
        tile.set_size_request(width, height);
        fixed.put(&tile, x, y);
    }
    if let Some(viewport) = map.viewport {
        let (x, y, width, height) = minimap_rect(viewport, size);
        let outline = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        outline.add_css_class("workspace-pill-mini-viewport");
        outline.set_size_request(width + 1, height + 1);
        fixed.put(&outline, x, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mshell_config::schema::config::TagAccent;

    #[test]
    fn state_precedence_is_focused_urgent_occupied_empty() {
        assert_eq!(tag_state(true, true, 3), TagState::Focused);
        assert_eq!(tag_state(false, true, 3), TagState::Urgent);
        assert_eq!(tag_state(false, false, 3), TagState::Occupied);
        assert_eq!(tag_state(false, false, 0), TagState::Empty);
    }

    #[test]
    fn clicking_active_workspace_is_noop_but_other_workspace_dispatches() {
        assert!(!workspace_click_dispatches(0b000001, 0b000001));
        assert!(workspace_click_dispatches(0b000001, 0b000010));
        assert!(!workspace_click_dispatches(0b000001, 0));
    }

    #[test]
    fn default_config_keeps_todays_classes_and_digits() {
        let cfg = WorkspaceSwitcherConfig::default();
        assert_eq!(
            tag_classes(&cfg, TagState::Focused, 2, false),
            [
                "workspace-pill",
                "workspace-active",
                "workspace-has-windows",
                "workspace-accent-primary"
            ]
        );
        assert_eq!(
            tag_classes(&cfg, TagState::Occupied, 1, false),
            [
                "workspace-pill",
                "workspace-has-windows",
                "workspace-accent-primary"
            ]
        );
        assert_eq!(
            tag_classes(&cfg, TagState::Empty, 0, false),
            ["workspace-pill"]
        );
        assert_eq!(
            tag_classes(&cfg, TagState::Urgent, 1, false),
            [
                "workspace-pill",
                "workspace-urgent",
                "workspace-has-windows",
                "workspace-accent-error"
            ]
        );
        for state in [
            TagState::Focused,
            TagState::Urgent,
            TagState::Occupied,
            TagState::Empty,
        ] {
            assert_eq!(tag_label(&cfg, state, 4), "4");
            assert!(uses_font_awesome_number(&cfg, state, 4));
        }
        assert!(!uses_font_awesome_number(&cfg, TagState::Empty, 6));
    }

    #[test]
    fn per_state_glyphs_and_accents() {
        let cfg = WorkspaceSwitcherConfig {
            glyph_focused: "🌕".into(),
            glyph_urgent: "🌟".into(),
            glyph_occupied: "🌗".into(),
            glyph_empty: " ".into(),
            accent_occupied: TagAccent::Tertiary,
            accent_focused: TagAccent::Secondary,
            ..Default::default()
        };
        assert_eq!(tag_label(&cfg, TagState::Focused, 1), "🌕");
        assert_eq!(tag_label(&cfg, TagState::Urgent, 1), "🌟");
        assert_eq!(tag_label(&cfg, TagState::Occupied, 1), "🌗");
        assert_eq!(tag_label(&cfg, TagState::Empty, 7), "7", "blank = number");
        assert!(!uses_font_awesome_number(&cfg, TagState::Empty, 1));
        assert!(
            tag_classes(&cfg, TagState::Occupied, 1, false).contains(&"workspace-accent-tertiary")
        );
        let focused = tag_classes(&cfg, TagState::Focused, 1, true);
        assert!(focused.contains(&"workspace-accent-secondary"));
        assert!(focused.contains(&"workspace-minimap"));
    }

    #[test]
    fn minimap_sizes_follow_the_aspect_within_bounds() {
        assert_eq!(minimap_size(16.0 / 9.0), (25, 14));
        assert_eq!(minimap_size(0.2), (14, 14));
        assert_eq!(minimap_size(10.0), (44, 14));
        assert_eq!(minimap_size(f32::NAN), (25, 14));
    }

    #[test]
    fn minimap_rects_keep_a_gap_and_a_pixel() {
        // Two half-width tiles in a 24 px map: 0..11 and 12..23.
        assert_eq!(
            minimap_rect((0.0, 0.0, 0.5, 1.0), (24, 14)),
            (0.0, 0.0, 11, 13)
        );
        assert_eq!(
            minimap_rect((0.5, 0.0, 0.5, 1.0), (24, 14)),
            (12.0, 0.0, 11, 13)
        );
        // A sliver still shows.
        assert_eq!(minimap_rect((0.9, 0.0, 0.001, 0.01), (24, 14)).2, 1);
    }
}
