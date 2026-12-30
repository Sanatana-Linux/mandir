//! mvisual — interactive GTK4 design tool for mandir's tiling layouts
//! × per-output, per-workspace layout pinning.
//!
//! niri ships `niri-visual-tests` to inspect a single layout under a
//! single configuration. mvisual goes wider:
//!
//! 1. **Catalogue thumbnails.** All 14 tile-able layouts render side
//!    by side at the current parameters — pick one and the big
//!    preview switches to it. Direct visual comparison, not click-
//!    cycle inspection.
//! 2. **Per-output workspace preview.** Output and workspace selectors
//!    address separate layout/parameter slots. Two outputs can therefore
//!    show the same workspace with different tiling layouts, matching the
//!    compositor's output-local layout ownership. This is a local preview;
//!    mvisual does not dispatch changes to the running compositor.
//! 3. **Live geometry.** Every tweak (window count / mfact / nmaster
//!    / gaps / focused index / scroller proportion) re-runs the same
//!    `arrange()` the compositor calls. The arithmetic is the
//!    standalone `mandir-layouts` crate — what you see is what
//!    mandir will tile.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::cairo;
use gtk::glib;
use gtk::prelude::*;
use gtk::{
    Adjustment, Application, ApplicationWindow, Box as GtkBox, DrawingArea, Frame, Grid, HeaderBar,
    Label, Orientation, Scale, SpinButton, ToggleButton,
};
use gtk4 as gtk;

use mandir_layouts::{ArrangeCtx, GapConfig, LayoutId, MAX_TAGS as MAX_WORKSPACES, Rect, arrange};

const APP_ID: &str = "dev.mandir.visual";
const PREVIEW_OUTPUTS: usize = 2;

// ── State ────────────────────────────────────────────────────────────────────

#[derive(Clone)]
struct LayoutParams {
    layout: LayoutId,
    n_windows: u32,
    mfact: f32,
    nmaster: u32,
    inner_gap: i32,
    outer_gap: i32,
    focus: u32, // 1-based, 0 = no focus
    scroller_prop: f32,
}

impl Default for LayoutParams {
    fn default() -> Self {
        Self {
            layout: LayoutId::Tile,
            n_windows: 3,
            mfact: 0.55,
            nmaster: 1,
            inner_gap: 8,
            outer_gap: 12,
            focus: 1,
            scroller_prop: 0.8,
        }
    }
}

struct AppState {
    per_output: Vec<Vec<LayoutParams>>, // workspace 0 unused on each output
    current_output: usize,
    current_workspace: usize,
}

impl AppState {
    fn new() -> Self {
        let seeds = LayoutId::all_tileable();
        let mut per_output =
            vec![vec![LayoutParams::default(); MAX_WORKSPACES + 1]; PREVIEW_OUTPUTS];
        for (output, workspaces) in per_output.iter_mut().enumerate() {
            for workspace in 1..=MAX_WORKSPACES {
                // Offset the demo layouts per output so the same workspace
                // visibly starts with independent layouts on each monitor.
                workspaces[workspace].layout = seeds[(workspace - 1 + output) % seeds.len()];
            }
        }
        Self {
            per_output,
            current_output: 0,
            current_workspace: 1,
        }
    }

    fn current(&self) -> &LayoutParams {
        &self.per_output[self.current_output][self.current_workspace]
    }

    fn current_mut(&mut self) -> &mut LayoutParams {
        &mut self.per_output[self.current_output][self.current_workspace]
    }
}

// ── Rendering ────────────────────────────────────────────────────────────────

fn render_layout(cr: &cairo::Context, w: i32, h: i32, p: &LayoutParams, big: bool) {
    // Background.
    let bg = if big {
        (0.08, 0.09, 0.12)
    } else {
        (0.06, 0.07, 0.09)
    };
    cr.set_source_rgb(bg.0, bg.1, bg.2);
    let _ = cr.paint();

    if p.n_windows == 0 || w < 4 || h < 4 {
        return;
    }

    // Floating: the real arrange() returns nothing (clients keep their
    // own float_geom). Draw a small cascade so the catalogue tile reads
    // as "stacking".
    if p.layout == LayoutId::Floating {
        let n = p.n_windows.min(4) as i32;
        let bw = w as f64 * 0.55;
        let bh = h as f64 * 0.55;
        let step_x = (w as f64 - bw) / (n.max(2) as f64);
        let step_y = (h as f64 - bh) / (n.max(2) as f64);
        for i in 0..n {
            let (r, g, b) = hsv_to_rgb(i as f64 / n.max(1) as f64, 0.42, 0.78);
            let alpha = if big { 0.92 } else { 0.85 };
            cr.set_source_rgba(r, g, b, alpha);
            cr.rectangle(i as f64 * step_x, i as f64 * step_y, bw, bh);
            let _ = cr.fill_preserve();
            cr.set_source_rgba(r * 0.5, g * 0.5, b * 0.5, 1.0);
            cr.set_line_width(if big { 1.5 } else { 1.0 });
            let _ = cr.stroke();
        }
        return;
    }

    let tiled: Vec<usize> = (0..p.n_windows as usize).collect();
    let proportions = vec![p.scroller_prop; p.n_windows as usize];
    let gaps = GapConfig {
        gappih: p.inner_gap,
        gappiv: p.inner_gap,
        gappoh: p.outer_gap,
        gappov: p.outer_gap,
    };
    let focus_pos = if p.focus >= 1 && (p.focus as usize) <= tiled.len() {
        Some(p.focus as usize - 1)
    } else {
        None
    };
    let ctx = ArrangeCtx {
        work_area: Rect::new(0, 0, w, h),
        tiled: &tiled,
        nmaster: p.nmaster,
        mfact: p.mfact,
        gaps: &gaps,
        scroller_proportions: &proportions,
        default_scroller_proportion: p.scroller_prop,
        focused_tiled_pos: focus_pos,
        scroller_structs: 24,
        scroller_focus_center: true,
        scroller_prefer_center: true,
        scroller_prefer_overspread: false,
        center_master_overspread: false,
        center_when_single_stack: true,
    };
    let result = arrange(p.layout, &ctx);

    let n = result.len().max(1) as f64;
    for (i, rect) in result {
        if rect.width <= 0 || rect.height <= 0 {
            continue;
        }
        let is_focus = focus_pos == Some(i);
        let (r, g, b) = if is_focus {
            (0.95, 0.50, 0.30)
        } else {
            let hue = (i as f64) / n;
            hsv_to_rgb(hue, 0.42, 0.78)
        };
        let alpha = if big { 0.92 } else { 0.85 };
        cr.set_source_rgba(r, g, b, alpha);
        cr.rectangle(
            rect.x as f64,
            rect.y as f64,
            rect.width as f64,
            rect.height as f64,
        );
        let _ = cr.fill_preserve();
        cr.set_source_rgba(r * 0.5, g * 0.5, b * 0.5, 1.0);
        cr.set_line_width(if big { 1.5 } else { 1.0 });
        let _ = cr.stroke();

        // Index label inside each rect (only when reasonably big).
        if big && rect.width > 28 && rect.height > 22 {
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.85);
            cr.set_font_size(14.0);
            let label = format!("{}", i + 1);
            cr.move_to(rect.x as f64 + 8.0, rect.y as f64 + 18.0);
            let _ = cr.show_text(&label);
        }
    }
}

fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (f64, f64, f64) {
    let h = h.fract().abs();
    let i = (h * 6.0).floor() as i32 % 6;
    let f = h * 6.0 - (h * 6.0).floor();
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match i {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

// ── UI assembly ──────────────────────────────────────────────────────────────

struct Ui {
    thumbs: Vec<DrawingArea>,
    big: DrawingArea,
    selected_label: Label,
    layout_summary_label: Label,
    n_windows_spin: SpinButton,
    mfact_scale: Scale,
    nmaster_spin: SpinButton,
    inner_gap_spin: SpinButton,
    outer_gap_spin: SpinButton,
    focus_spin: SpinButton,
    scroller_scale: Scale,
    output_toggles: Vec<ToggleButton>,
    workspace_toggles: Vec<ToggleButton>,
}

fn redraw_all(ui: &Ui) {
    for t in &ui.thumbs {
        t.queue_draw();
    }
    ui.big.queue_draw();
}

fn refresh_layout_summary(ui: &Ui, state: &AppState) {
    let same_workspace = state
        .per_output
        .iter()
        .enumerate()
        .map(|(output, workspaces)| {
            format!(
                "Output {}: {}",
                output + 1,
                workspaces[state.current_workspace].layout.name()
            )
        })
        .collect::<Vec<_>>()
        .join(" · ");
    ui.layout_summary_label.set_text(&format!(
        "Output {} · Workspace {}  |  Same workspace: {same_workspace}",
        state.current_output + 1,
        state.current_workspace
    ));
}

fn refresh_controls_from_state(ui: &Ui, state: &AppState, suppress: &Cell<bool>) {
    suppress.set(true);
    let p = state.current().clone();

    ui.selected_label.set_markup(&format!(
        "<b>{}</b>  ({})",
        p.layout.name(),
        p.layout.symbol()
    ));

    ui.n_windows_spin.set_value(p.n_windows as f64);
    ui.mfact_scale.set_value(p.mfact as f64);
    ui.nmaster_spin.set_value(p.nmaster as f64);
    ui.inner_gap_spin.set_value(p.inner_gap as f64);
    ui.outer_gap_spin.set_value(p.outer_gap as f64);
    ui.focus_spin.set_range(0.0, p.n_windows.max(1) as f64);
    ui.focus_spin.set_value(p.focus as f64);
    ui.scroller_scale.set_value(p.scroller_prop as f64);

    for (i, b) in ui.output_toggles.iter().enumerate() {
        b.set_active(i == state.current_output);
    }
    for (i, b) in ui.workspace_toggles.iter().enumerate() {
        b.set_active(i + 1 == state.current_workspace);
    }
    refresh_layout_summary(ui, state);
    suppress.set(false);
}

fn build_thumbnail(
    state: Rc<RefCell<AppState>>,
    ui_cell: Rc<RefCell<Option<Rc<Ui>>>>,
    layout: LayoutId,
) -> (Frame, DrawingArea) {
    let frame = Frame::new(Some(layout.name()));
    frame.set_label_align(0.5);
    frame.add_css_class("mvisual-thumb");

    let area = DrawingArea::builder()
        .content_width(180)
        .content_height(110)
        .build();
    let frame_state = state.clone();
    area.set_draw_func(move |_, cr, w, h| {
        let st = frame_state.borrow();
        let mut p = st.current().clone();
        p.layout = layout;
        render_layout(cr, w, h, &p, false);
    });

    // Click → set the selected output/workspace's layout to this one.
    let gesture = gtk::GestureClick::new();
    let click_state = state.clone();
    let click_ui = ui_cell.clone();
    gesture.connect_pressed(move |gesture, _, _, _| {
        gesture.set_state(gtk::EventSequenceState::Claimed);
        click_state.borrow_mut().current_mut().layout = layout;
        if let Some(ui) = click_ui.borrow().as_ref() {
            ui.selected_label.set_markup(&format!(
                "<b>{}</b>  ({})",
                layout.name(),
                layout.symbol()
            ));
            refresh_layout_summary(ui, &click_state.borrow());
            redraw_all(ui);
        }
    });
    area.add_controller(gesture);

    frame.set_child(Some(&area));
    (frame, area)
}

fn build_catalogue(
    state: Rc<RefCell<AppState>>,
    ui_cell: Rc<RefCell<Option<Rc<Ui>>>>,
) -> (GtkBox, Vec<DrawingArea>) {
    let outer = GtkBox::new(Orientation::Vertical, 6);
    outer.set_margin_start(12);
    outer.set_margin_end(12);
    outer.set_margin_top(12);
    outer.set_margin_bottom(12);

    let title = Label::new(Some("Layout catalogue"));
    title.add_css_class("title-4");
    title.set_xalign(0.0);
    outer.append(&title);

    let grid = Grid::new();
    grid.set_row_spacing(8);
    grid.set_column_spacing(8);
    grid.set_row_homogeneous(true);
    grid.set_column_homogeneous(true);

    let layouts = LayoutId::all_tileable();
    let cols: i32 = 4;
    let mut areas = Vec::with_capacity(layouts.len());

    for (i, layout) in layouts.iter().enumerate() {
        let (frame, area) = build_thumbnail(state.clone(), ui_cell.clone(), *layout);
        let row = (i as i32) / cols;
        let col = (i as i32) % cols;
        grid.attach(&frame, col, row, 1, 1);
        areas.push(area);
    }

    outer.append(&grid);
    (outer, areas)
}

struct ParamsPanel {
    root: GtkBox,
    big: DrawingArea,
    n_windows_spin: SpinButton,
    mfact_scale: Scale,
    nmaster_spin: SpinButton,
    inner_gap_spin: SpinButton,
    outer_gap_spin: SpinButton,
    focus_spin: SpinButton,
    scroller_scale: Scale,
    selected_label: Label,
    layout_summary_label: Label,
}

fn build_params_panel(
    state: Rc<RefCell<AppState>>,
    suppress: Rc<Cell<bool>>,
    ui_cell: Rc<RefCell<Option<Rc<Ui>>>>,
) -> ParamsPanel {
    let outer = GtkBox::new(Orientation::Vertical, 8);
    outer.set_margin_start(12);
    outer.set_margin_end(12);
    outer.set_margin_top(12);
    outer.set_margin_bottom(12);

    let selected_label = Label::new(None);
    selected_label.set_xalign(0.0);
    selected_label.add_css_class("title-3");
    outer.append(&selected_label);

    let layout_summary_label = Label::new(None);
    layout_summary_label.set_xalign(0.0);
    layout_summary_label.add_css_class("dim-label");
    layout_summary_label.set_use_markup(false);
    outer.append(&layout_summary_label);

    let big = DrawingArea::builder()
        .content_width(640)
        .content_height(380)
        .vexpand(true)
        .hexpand(true)
        .build();
    let big_state = state.clone();
    big.set_draw_func(move |_, cr, w, h| {
        let st = big_state.borrow();
        render_layout(cr, w, h, st.current(), true);
    });
    let big_frame = Frame::new(None);
    big_frame.set_child(Some(&big));
    big_frame.set_vexpand(true);
    big_frame.set_hexpand(true);
    outer.append(&big_frame);

    // Parameters grid.
    let params = Grid::new();
    params.set_row_spacing(6);
    params.set_column_spacing(10);
    params.set_margin_top(8);

    let mk_label = |s: &str| {
        let l = Label::new(Some(s));
        l.set_xalign(0.0);
        l.set_width_chars(14);
        l
    };

    // Window count.
    let n_windows_spin = SpinButton::with_range(0.0, 16.0, 1.0);
    n_windows_spin.set_value(3.0);
    params.attach(&mk_label("Windows"), 0, 0, 1, 1);
    params.attach(&n_windows_spin, 1, 0, 1, 1);

    // Master count.
    let nmaster_spin = SpinButton::with_range(1.0, 8.0, 1.0);
    nmaster_spin.set_value(1.0);
    params.attach(&mk_label("nmaster"), 0, 1, 1, 1);
    params.attach(&nmaster_spin, 1, 1, 1, 1);

    // mfact.
    let mfact_adj = Adjustment::new(0.55, 0.10, 0.90, 0.05, 0.10, 0.0);
    let mfact_scale = Scale::new(Orientation::Horizontal, Some(&mfact_adj));
    mfact_scale.set_digits(2);
    mfact_scale.set_value_pos(gtk::PositionType::Right);
    mfact_scale.set_hexpand(true);
    mfact_scale.set_width_request(220);
    params.attach(&mk_label("mfact"), 2, 0, 1, 1);
    params.attach(&mfact_scale, 3, 0, 1, 1);

    // Scroller proportion.
    let scroller_adj = Adjustment::new(0.80, 0.40, 1.0, 0.05, 0.10, 0.0);
    let scroller_scale = Scale::new(Orientation::Horizontal, Some(&scroller_adj));
    scroller_scale.set_digits(2);
    scroller_scale.set_value_pos(gtk::PositionType::Right);
    scroller_scale.set_hexpand(true);
    params.attach(&mk_label("scroller p"), 2, 1, 1, 1);
    params.attach(&scroller_scale, 3, 1, 1, 1);

    // Inner gap.
    let inner_gap_spin = SpinButton::with_range(0.0, 60.0, 1.0);
    inner_gap_spin.set_value(8.0);
    params.attach(&mk_label("Inner gap"), 0, 2, 1, 1);
    params.attach(&inner_gap_spin, 1, 2, 1, 1);

    // Outer gap.
    let outer_gap_spin = SpinButton::with_range(0.0, 80.0, 1.0);
    outer_gap_spin.set_value(12.0);
    params.attach(&mk_label("Outer gap"), 0, 3, 1, 1);
    params.attach(&outer_gap_spin, 1, 3, 1, 1);

    // Focused index (1-based; 0 = none).
    let focus_spin = SpinButton::with_range(0.0, 16.0, 1.0);
    focus_spin.set_value(1.0);
    params.attach(&mk_label("Focus"), 2, 2, 1, 1);
    params.attach(&focus_spin, 3, 2, 1, 1);

    outer.append(&params);

    // ── Wire signals ───────────────────────────────────────────────────────
    macro_rules! wire {
        ($widget:expr_2021, $sig:ident, $apply:expr_2021) => {{
            let s = state.clone();
            let sup = suppress.clone();
            let uic = ui_cell.clone();
            $widget.$sig(move |w| {
                if sup.get() {
                    return;
                }
                let mut st = s.borrow_mut();
                $apply(&mut *st.current_mut(), w);
                drop(st);
                if let Some(ui) = uic.borrow().as_ref() {
                    refresh_controls_from_state(ui, &s.borrow(), &sup);
                    redraw_all(ui);
                }
            });
        }};
    }

    wire!(
        n_windows_spin,
        connect_value_changed,
        |p: &mut LayoutParams, w: &SpinButton| {
            p.n_windows = w.value() as u32;
            if p.focus > p.n_windows {
                p.focus = p.n_windows;
            }
        }
    );
    wire!(
        nmaster_spin,
        connect_value_changed,
        |p: &mut LayoutParams, w: &SpinButton| {
            p.nmaster = w.value().max(1.0) as u32;
        }
    );
    wire!(
        mfact_scale,
        connect_value_changed,
        |p: &mut LayoutParams, w: &Scale| {
            p.mfact = w.value() as f32;
        }
    );
    wire!(
        scroller_scale,
        connect_value_changed,
        |p: &mut LayoutParams, w: &Scale| {
            p.scroller_prop = w.value() as f32;
        }
    );
    wire!(
        inner_gap_spin,
        connect_value_changed,
        |p: &mut LayoutParams, w: &SpinButton| {
            p.inner_gap = w.value() as i32;
        }
    );
    wire!(
        outer_gap_spin,
        connect_value_changed,
        |p: &mut LayoutParams, w: &SpinButton| {
            p.outer_gap = w.value() as i32;
        }
    );
    wire!(
        focus_spin,
        connect_value_changed,
        |p: &mut LayoutParams, w: &SpinButton| {
            p.focus = w.value() as u32;
        }
    );

    ParamsPanel {
        root: outer,
        big,
        n_windows_spin,
        mfact_scale,
        nmaster_spin,
        inner_gap_spin,
        outer_gap_spin,
        focus_spin,
        scroller_scale,
        selected_label,
        layout_summary_label,
    }
}

fn build_workspace_rail(
    state: Rc<RefCell<AppState>>,
    suppress: Rc<Cell<bool>>,
    ui_cell: Rc<RefCell<Option<Rc<Ui>>>>,
) -> (GtkBox, Vec<ToggleButton>) {
    let bar = GtkBox::new(Orientation::Horizontal, 4);
    bar.set_margin_start(12);
    bar.set_margin_end(12);
    bar.set_margin_top(4);
    bar.set_margin_bottom(8);
    bar.set_halign(gtk::Align::Center);

    let label = Label::new(Some("Workspace  "));
    label.add_css_class("dim-label");
    bar.append(&label);

    let mut toggles = Vec::with_capacity(MAX_WORKSPACES);
    for workspace in 1..=MAX_WORKSPACES {
        let b = ToggleButton::with_label(&format!("{workspace}"));
        b.set_size_request(40, 32);
        if workspace == 1 {
            b.set_active(true);
        }
        let s = state.clone();
        let sup = suppress.clone();
        let uic = ui_cell.clone();
        b.connect_toggled(move |btn| {
            if sup.get() {
                return;
            }
            if !btn.is_active() {
                // Don't allow deselecting the active workspace; force it back on.
                sup.set(true);
                btn.set_active(true);
                sup.set(false);
                return;
            }
            s.borrow_mut().current_workspace = workspace;
            if let Some(ui) = uic.borrow().as_ref() {
                refresh_controls_from_state(ui, &s.borrow(), &sup);
                redraw_all(ui);
            }
        });
        bar.append(&b);
        toggles.push(b);
    }

    (bar, toggles)
}

fn build_output_rail(
    state: Rc<RefCell<AppState>>,
    suppress: Rc<Cell<bool>>,
    ui_cell: Rc<RefCell<Option<Rc<Ui>>>>,
) -> (GtkBox, Vec<ToggleButton>) {
    let bar = GtkBox::new(Orientation::Horizontal, 4);
    bar.set_margin_start(12);
    bar.set_margin_end(12);
    bar.set_margin_top(8);
    bar.set_halign(gtk::Align::Center);

    let label = Label::new(Some("Preview output  "));
    label.add_css_class("dim-label");
    bar.append(&label);

    let mut toggles = Vec::with_capacity(PREVIEW_OUTPUTS);
    for output in 0..PREVIEW_OUTPUTS {
        let b = ToggleButton::with_label(&format!("Output {}", output + 1));
        b.set_size_request(96, 32);
        b.set_active(output == 0);

        let s = state.clone();
        let sup = suppress.clone();
        let uic = ui_cell.clone();
        b.connect_toggled(move |btn| {
            if sup.get() {
                return;
            }
            if !btn.is_active() {
                sup.set(true);
                btn.set_active(true);
                sup.set(false);
                return;
            }
            s.borrow_mut().current_output = output;
            if let Some(ui) = uic.borrow().as_ref() {
                refresh_controls_from_state(ui, &s.borrow(), &sup);
                redraw_all(ui);
            }
        });
        bar.append(&b);
        toggles.push(b);
    }

    (bar, toggles)
}

fn build_ui(app: &Application) {
    let state = Rc::new(RefCell::new(AppState::new()));
    let suppress = Rc::new(Cell::new(false));
    let ui_cell: Rc<RefCell<Option<Rc<Ui>>>> = Rc::new(RefCell::new(None));

    let window = ApplicationWindow::builder()
        .application(app)
        .title("mandir • visual")
        .default_width(1280)
        .default_height(820)
        .build();

    let header = HeaderBar::builder().show_title_buttons(true).build();
    let title = Label::new(None);
    title.set_markup("<b>mandir</b> • visual");
    header.set_title_widget(Some(&title));
    window.set_titlebar(Some(&header));

    let outer = GtkBox::new(Orientation::Vertical, 0);
    let body = GtkBox::new(Orientation::Horizontal, 0);
    body.set_vexpand(true);
    body.set_hexpand(true);

    let (catalogue, thumb_areas) = build_catalogue(state.clone(), ui_cell.clone());
    catalogue.set_width_request(820);

    let panel = build_params_panel(state.clone(), suppress.clone(), ui_cell.clone());
    panel.root.set_hexpand(true);

    body.append(&catalogue);
    body.append(&panel.root);

    let (output_rail, output_toggles) =
        build_output_rail(state.clone(), suppress.clone(), ui_cell.clone());
    let (workspace_rail, workspace_toggles) =
        build_workspace_rail(state.clone(), suppress.clone(), ui_cell.clone());

    outer.append(&body);
    outer.append(&output_rail);
    outer.append(&workspace_rail);
    window.set_child(Some(&outer));

    let ui = Rc::new(Ui {
        thumbs: thumb_areas,
        big: panel.big,
        selected_label: panel.selected_label,
        layout_summary_label: panel.layout_summary_label,
        n_windows_spin: panel.n_windows_spin,
        mfact_scale: panel.mfact_scale,
        nmaster_spin: panel.nmaster_spin,
        inner_gap_spin: panel.inner_gap_spin,
        outer_gap_spin: panel.outer_gap_spin,
        focus_spin: panel.focus_spin,
        scroller_scale: panel.scroller_scale,
        output_toggles,
        workspace_toggles,
    });
    *ui_cell.borrow_mut() = Some(ui.clone());

    refresh_controls_from_state(&ui, &state.borrow(), &suppress);
    redraw_all(&ui);

    window.present();
}

fn main() -> glib::ExitCode {
    // `NON_UNIQUE` disables GApplication's "single instance" registration:
    // without it, a stale dbus name (or a parallel `cargo run` from a
    // previous session) makes the second start register as *remote*,
    // forward `activate` to the (now-dead) primary, and quit immediately —
    // the symptom is "window flashes on screen and disappears". mvisual
    // is a developer / design tool, multiple instances are fine.
    let app = Application::builder()
        .application_id(APP_ID)
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(build_ui);
    app.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_output_and_workspace_is_seeded_for_preview() {
        let s = AppState::new();
        let seeds = LayoutId::all_tileable();
        for (output, workspaces) in s.per_output.iter().enumerate() {
            for workspace in 1..=MAX_WORKSPACES {
                assert_eq!(
                    workspaces[workspace].layout,
                    seeds[(workspace - 1 + output) % seeds.len()]
                );
            }
        }
    }

    #[test]
    fn same_workspace_keeps_independent_layouts_per_output() {
        let mut s = AppState::new();
        s.current_workspace = 4;
        s.current_output = 0;
        s.current_mut().layout = LayoutId::Dwindle;
        s.current_mut().mfact = 0.42;
        s.current_output = 1;
        s.current_mut().layout = LayoutId::Grid;

        assert_eq!(s.current().layout, LayoutId::Grid);
        s.current_output = 0;
        assert_eq!(s.current().layout, LayoutId::Dwindle);
        assert_eq!(s.current().mfact, 0.42);
    }

    #[test]
    fn workspace_layouts_survive_switches_independently_on_each_output() {
        let mut s = AppState::new();
        s.current_output = 0;
        s.current_workspace = 4;
        s.current_mut().layout = LayoutId::Dwindle;
        s.current_output = 1;
        s.current_workspace = 4;
        s.current_mut().layout = LayoutId::Grid;

        s.current_workspace = 1;
        s.current_workspace = 4;
        assert_eq!(s.current().layout, LayoutId::Grid);
        s.current_output = 0;
        assert_eq!(s.current().layout, LayoutId::Dwindle);
        assert_eq!(s.current().mfact, 0.42);
    }

    #[test]
    fn hsv_to_rgb_keeps_in_unit_cube() {
        for h in [0.0, 0.17, 0.33, 0.5, 0.67, 0.83, 0.99, 1.0] {
            let (r, g, b) = hsv_to_rgb(h, 0.5, 0.8);
            assert!((0.0..=1.0).contains(&r), "r={r} for h={h}");
            assert!((0.0..=1.0).contains(&g), "g={g} for h={h}");
            assert!((0.0..=1.0).contains(&b), "b={b} for h={h}");
        }
    }
}
