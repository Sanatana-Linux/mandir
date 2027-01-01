//! Layout arithmetic for mandir's tiling algorithms (68 tileable
//! layouts plus the pseudo-layout `Overview`).
//!
//! Pure functions — no Wayland, smithay, or wlroots dependencies. The
//! compositor binary re-exports this crate via `crate::layout::*`; the
//! interactive previews of every layout × per-tag pinning combination.

mod algorithms;
pub use algorithms::*;

/// Axis-aligned bounding box.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    pub fn area(&self) -> i32 {
        self.width * self.height
    }

    /// The rect a client's border/shadow should actually be drawn at:
    /// `self` (the compositor-assigned slot -- `float_geom` for a
    /// floating window, the tile slot otherwise) shrunk on whichever
    /// axis `actual` (the client's own live committed buffer size) is
    /// smaller. Anchored at the slot's own top-left, never grown past
    /// the slot (a client larger than its slot is already being
    /// clipped elsewhere).
    ///
    /// Exists because a floating window's slot is pinned by its
    /// window rule and doesn't shrink when the client itself does --
    /// e.g. an app switching from its full skin to a much smaller
    /// mini/strip skin inside a windowrule-fixed float_geom. Border
    /// already special-cased this inline; shadow used the raw slot
    /// unconditionally and never followed the client down.
    pub fn clamped_to_actual_size(&self, actual_width: i32, actual_height: i32) -> Rect {
        let mut r = *self;
        if actual_width > 0 && actual_width < r.width {
            r.width = actual_width;
        }
        if actual_height > 0 && actual_height < r.height {
            r.height = actual_height;
        }
        r
    }
}

/// Per-tag layout state stored on each monitor.
#[derive(Debug, Clone)]
pub struct Pertag {
    /// Current tag index (1-based).
    pub curtag: usize,
    /// Previous tag index.
    pub prevtag: usize,
    /// Layouts per tag (indexed 0 = overview, 1..=MAXTAGS).
    pub ltidxs: Vec<LayoutId>,
    /// mfact per tag.
    pub mfacts: Vec<f32>,
    /// nmaster per tag.
    pub nmasters: Vec<u32>,
    /// Gap config per tag.
    pub gaps: Vec<GapConfig>,
    /// `true` for tags where the user explicitly picked the layout
    /// via `setlayout` / `switch_layout` action. Adaptive layout
    /// (`Config::auto_layout = true`) skips auto-selection on these
    /// tags so a deliberate user choice is never overridden by a
    /// heuristic.
    pub user_picked_layout: Vec<bool>,
    /// Per-tag wallpaper hint set by `tagrule = id:N, wallpaper:path`
    /// (W3.6). Compositor stores the string verbatim; wallpaper
    /// daemons (swaybg / noctalia / custom) read it from the
    /// dwl-ipc broadcast or state.json on tag-switch and swap
    /// accordingly. Empty string = "no per-tag override; use the
    /// session-default wallpaper".
    pub wallpapers: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct GapConfig {
    pub gappih: i32,
    pub gappiv: i32,
    pub gappoh: i32,
    pub gappov: i32,
}

pub const MAX_TAGS: usize = 9;

impl Pertag {
    pub fn new(default_layout: LayoutId, default_mfact: f32, default_nmaster: u32) -> Self {
        Pertag {
            curtag: 1,
            prevtag: 1,
            ltidxs: vec![default_layout; MAX_TAGS + 1],
            mfacts: vec![default_mfact; MAX_TAGS + 1],
            nmasters: vec![default_nmaster; MAX_TAGS + 1],
            gaps: vec![GapConfig::default(); MAX_TAGS + 1],
            user_picked_layout: vec![false; MAX_TAGS + 1],
            wallpapers: vec![String::new(); MAX_TAGS + 1],
        }
    }

    /// Override per-tag default layouts from config `taglayout` entries —
    /// `(tag_1_based, layout_name)`. Out-of-range tags and unknown layout
    /// names are ignored. Marks each seeded tag as user-picked so the
    /// auto-layout heuristic doesn't override an explicit choice.
    pub fn seed_taglayouts(&mut self, taglayouts: &[(u32, String)]) {
        for (tag, name) in taglayouts {
            let t = *tag as usize;
            if t == 0 || t >= self.ltidxs.len() {
                continue;
            }
            if let Some(id) = LayoutId::from_name(name) {
                self.ltidxs[t] = id;
                if t < self.user_picked_layout.len() {
                    self.user_picked_layout[t] = true;
                }
            }
        }
    }
}

/// Layout identifier matching C `enum { TILE, SCROLLER, ... }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayoutId {
    Tile,
    Scroller,
    Grid,
    Monocle,
    /// mandir's default layout: master column + tabbed stack column.
    #[default]
    Deck,
    CenterTile,
    RightTile,
    TgMix,
    Dwindle,
    /// Stacking / floating desktop — the tiler produces no geometry;
    /// every client keeps its own `float_geom`. The compositor
    /// auto-floats tiled clients and cascades their placement in
    /// `reconcile_floating_layout`.
    Floating,
    /// Content-aware, self-arranging desktop (GNOME's "Mosaic" concept).
    /// Like `Floating`, the tiler produces no geometry here — the
    /// compositor auto-floats governed clients and packs them with
    /// `mosaic_arrange` in `reconcile_mosaic_layout`, honouring each
    /// client's real xdg_toplevel min/max size and its own requested
    /// ("ideal") size instead of a fixed grid.
    Mosaic,
    /// Diagonal cascade (awesomewm `cascade`): every window the same
    /// size, each offset down-right from the previous.
    Cascade,
    /// Master column + diagonally cascaded stack column
    /// (awesomewm `cascadetile`).
    CascadeTile,
    /// Three balanced columns (awesomewm `thrizen`).
    Thrizen,
    /// Recursive longest-side halving — every window ends up with
    /// (near-)equal area (awesomewm `equalarea`, BSP-style).
    EqualArea,
    /// Fair terminal grid: balanced row counts, last row stretched
    /// full-width (awesomewm `termfair`).
    Termfair,
    /// Tabbed stack on the right + master column on the left.
    Mstab,
    /// Mirrored mstab: master on the right + tabbed stack on the left.
    MstabInverse,
    MstabTop,
    MstabBottom,
    DeckRight,
    DeckTop,
    DeckBottom,
    GridColumns,
    TgMixRight,
    TgMixTop,
    TgMixBottom,
    ThrizenRows,
    TermfairColumns,
    ScrollerVertical,
    DwindleR90,
    DwindleR180,
    DwindleR270,
    DwindleMx,
    DwindleMy,
    DwindleMd,
    DwindleMa,
    EqualAreaR90,
    EqualAreaR180,
    EqualAreaR270,
    EqualAreaMx,
    EqualAreaMy,
    EqualAreaMd,
    EqualAreaMa,
    SpiralR90,
    SpiralR180,
    SpiralR270,
    SpiralMx,
    SpiralMy,
    SpiralMd,
    SpiralMa,
    CascadeDownLeft,
    CascadeUpRight,
    CascadeUpLeft,
    CascadeTileRight,
    CascadeTileTop,
    CascadeTileBottom,
    MosaicColumns,
    /// Fibonacci/golden spiral recursive split.
    Spiral,
    /// Vertical splits: every window a full-height column.
    VStack,
    /// Horizontal splits: every window a full-width row.
    HStack,
    /// Master row on top, stack column below.
    TopTile,
    /// Master row at the bottom, stack above.
    BottomTile,
    /// Centered master row, slaves split above/below
    /// (horizontal counterpart of `CenterTile`; awesomewm
    /// `centerworkh`).
    CenterWorkH,
    /// Master box in the top-left corner, slaves in the remaining L.
    CornerTL,
    CornerTR,
    CornerBL,
    CornerBR,
    Overview,
}

impl LayoutId {
    /// Whether the layout gives its first `nmaster` tiled windows a master
    /// area (the rest form the stack).
    pub fn has_master(&self) -> bool {
        matches!(
            self,
            LayoutId::Tile
                | LayoutId::RightTile
                | LayoutId::Deck
                | LayoutId::CenterTile
                | LayoutId::TgMix
                | LayoutId::CascadeTile
                | LayoutId::Mstab
                | LayoutId::MstabInverse
                | LayoutId::MstabTop
                | LayoutId::MstabBottom
                | LayoutId::DeckRight
                | LayoutId::DeckTop
                | LayoutId::DeckBottom
                | LayoutId::TgMixRight
                | LayoutId::TgMixTop
                | LayoutId::TgMixBottom
                | LayoutId::CascadeTileRight
                | LayoutId::CascadeTileTop
                | LayoutId::CascadeTileBottom
                | LayoutId::TopTile
                | LayoutId::BottomTile
                | LayoutId::CornerTL
                | LayoutId::CornerTR
                | LayoutId::CornerBL
                | LayoutId::CornerBR
        )
    }

    pub fn symbol(&self) -> &'static str {
        match self {
            LayoutId::Tile => "T",
            LayoutId::Scroller => "S",
            LayoutId::Grid => "G",
            LayoutId::Monocle => "M",
            LayoutId::Deck => "K",
            LayoutId::CenterTile => "CT",
            LayoutId::RightTile => "RT",
            LayoutId::TgMix => "TG",
            LayoutId::Dwindle => "DW",
            LayoutId::Floating => "F",
            LayoutId::Mosaic => "MO",
            LayoutId::Cascade => "CS",
            LayoutId::CascadeTile => "CTI",
            LayoutId::Thrizen => "TZ",
            LayoutId::EqualArea => "EA",
            LayoutId::Termfair => "TF",
            LayoutId::Mstab => "MS",
            LayoutId::MstabInverse => "MSI",
            LayoutId::MstabTop => "MST",
            LayoutId::MstabBottom => "MSB",
            LayoutId::DeckRight => "DKR",
            LayoutId::DeckTop => "DKT",
            LayoutId::DeckBottom => "DKB",
            LayoutId::GridColumns => "GC",
            LayoutId::TgMixRight => "TGR",
            LayoutId::TgMixTop => "TGT",
            LayoutId::TgMixBottom => "TGB",
            LayoutId::ThrizenRows => "TZR",
            LayoutId::TermfairColumns => "TFC",
            LayoutId::ScrollerVertical => "SV",
            LayoutId::DwindleR90 => "DW90",
            LayoutId::DwindleR180 => "DW180",
            LayoutId::DwindleR270 => "DW270",
            LayoutId::DwindleMx => "DWMX",
            LayoutId::DwindleMy => "DWMY",
            LayoutId::DwindleMd => "DWMD",
            LayoutId::DwindleMa => "DWMA",
            LayoutId::EqualAreaR90 => "EA90",
            LayoutId::EqualAreaR180 => "EA180",
            LayoutId::EqualAreaR270 => "EA270",
            LayoutId::EqualAreaMx => "EAMX",
            LayoutId::EqualAreaMy => "EAMY",
            LayoutId::EqualAreaMd => "EAMD",
            LayoutId::EqualAreaMa => "EAMA",
            LayoutId::SpiralR90 => "SP90",
            LayoutId::SpiralR180 => "SP180",
            LayoutId::SpiralR270 => "SP270",
            LayoutId::SpiralMx => "SPMX",
            LayoutId::SpiralMy => "SPMY",
            LayoutId::SpiralMd => "SPMD",
            LayoutId::SpiralMa => "SPMA",
            LayoutId::CascadeDownLeft => "CDL",
            LayoutId::CascadeUpRight => "CUR",
            LayoutId::CascadeUpLeft => "CUL",
            LayoutId::CascadeTileRight => "CTR",
            LayoutId::CascadeTileTop => "CTT",
            LayoutId::CascadeTileBottom => "CTB",
            LayoutId::MosaicColumns => "MOC",
            LayoutId::Spiral => "SP",
            LayoutId::VStack => "VS",
            LayoutId::HStack => "HS",
            LayoutId::TopTile => "TP",
            LayoutId::BottomTile => "BT",
            LayoutId::CenterWorkH => "CWH",
            LayoutId::CornerTL => "C1",
            LayoutId::CornerTR => "C2",
            LayoutId::CornerBL => "C3",
            LayoutId::CornerBR => "C4",
            LayoutId::Overview => "󰃇",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            LayoutId::Tile => "tile",
            LayoutId::Scroller => "scroller",
            LayoutId::Grid => "grid",
            LayoutId::Monocle => "monocle",
            LayoutId::Deck => "deck",
            LayoutId::CenterTile => "center_tile",
            LayoutId::RightTile => "right_tile",
            LayoutId::TgMix => "tgmix",
            LayoutId::Dwindle => "dwindle",
            LayoutId::Floating => "floating",
            LayoutId::Mosaic => "mosaic",
            LayoutId::Cascade => "cascade",
            LayoutId::CascadeTile => "cascade_tile",
            LayoutId::Thrizen => "thrizen",
            LayoutId::EqualArea => "equalarea",
            LayoutId::Termfair => "termfair",
            LayoutId::Mstab => "mstab",
            LayoutId::MstabInverse => "mstab_inverse",
            LayoutId::MstabTop => "mstab_top",
            LayoutId::MstabBottom => "mstab_bottom",
            LayoutId::DeckRight => "deck_right",
            LayoutId::DeckTop => "deck_top",
            LayoutId::DeckBottom => "deck_bottom",
            LayoutId::GridColumns => "grid_columns",
            LayoutId::TgMixRight => "tgmix_right",
            LayoutId::TgMixTop => "tgmix_top",
            LayoutId::TgMixBottom => "tgmix_bottom",
            LayoutId::ThrizenRows => "thrizen_rows",
            LayoutId::TermfairColumns => "termfair_columns",
            LayoutId::ScrollerVertical => "scroller_vertical",
            LayoutId::DwindleR90 => "dwindle_r90",
            LayoutId::DwindleR180 => "dwindle_r180",
            LayoutId::DwindleR270 => "dwindle_r270",
            LayoutId::DwindleMx => "dwindle_mx",
            LayoutId::DwindleMy => "dwindle_my",
            LayoutId::DwindleMd => "dwindle_md",
            LayoutId::DwindleMa => "dwindle_ma",
            LayoutId::EqualAreaR90 => "equalarea_r90",
            LayoutId::EqualAreaR180 => "equalarea_r180",
            LayoutId::EqualAreaR270 => "equalarea_r270",
            LayoutId::EqualAreaMx => "equalarea_mx",
            LayoutId::EqualAreaMy => "equalarea_my",
            LayoutId::EqualAreaMd => "equalarea_md",
            LayoutId::EqualAreaMa => "equalarea_ma",
            LayoutId::SpiralR90 => "spiral_r90",
            LayoutId::SpiralR180 => "spiral_r180",
            LayoutId::SpiralR270 => "spiral_r270",
            LayoutId::SpiralMx => "spiral_mx",
            LayoutId::SpiralMy => "spiral_my",
            LayoutId::SpiralMd => "spiral_md",
            LayoutId::SpiralMa => "spiral_ma",
            LayoutId::CascadeDownLeft => "cascade_down_left",
            LayoutId::CascadeUpRight => "cascade_up_right",
            LayoutId::CascadeUpLeft => "cascade_up_left",
            LayoutId::CascadeTileRight => "cascade_tile_right",
            LayoutId::CascadeTileTop => "cascade_tile_top",
            LayoutId::CascadeTileBottom => "cascade_tile_bottom",
            LayoutId::MosaicColumns => "mosaic_columns",
            LayoutId::Spiral => "spiral",
            LayoutId::VStack => "vstack",
            LayoutId::HStack => "hstack",
            LayoutId::TopTile => "top_tile",
            LayoutId::BottomTile => "bottom_tile",
            LayoutId::CenterWorkH => "centerwork_h",
            LayoutId::CornerTL => "corner_tl",
            LayoutId::CornerTR => "corner_tr",
            LayoutId::CornerBL => "corner_bl",
            LayoutId::CornerBR => "corner_br",
            LayoutId::Overview => "overview",
        }
    }

    pub fn from_symbol(s: &str) -> Option<Self> {
        Self::all_tileable()
            .iter()
            .find(|l| l.symbol() == s)
            .copied()
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            // Historical spelling for the right-master arrangement.
            _ => Self::all_tileable().iter().find(|l| l.name() == s).copied(),
        }
    }

    /// All layouts offered in catalogues / pickers (excludes
    /// `Overview`, which is rendered via a separate code path).
    /// "Tileable" is historical — the list includes `Floating`, which
    /// produces no tiled geometry. Useful for layout catalogue UIs.
    /// catalogue UI.
    pub const fn all_tileable() -> &'static [LayoutId] {
        &[
            LayoutId::Tile,
            LayoutId::Scroller,
            LayoutId::Grid,
            LayoutId::Monocle,
            LayoutId::Deck,
            LayoutId::CenterTile,
            LayoutId::RightTile,
            LayoutId::TgMix,
            LayoutId::Dwindle,
            LayoutId::Floating,
            LayoutId::Mosaic,
            LayoutId::Cascade,
            LayoutId::CascadeTile,
            LayoutId::Thrizen,
            LayoutId::EqualArea,
            LayoutId::Termfair,
            LayoutId::Mstab,
            LayoutId::MstabInverse,
            LayoutId::MstabTop,
            LayoutId::MstabBottom,
            LayoutId::DeckRight,
            LayoutId::DeckTop,
            LayoutId::DeckBottom,
            LayoutId::GridColumns,
            LayoutId::TgMixRight,
            LayoutId::TgMixTop,
            LayoutId::TgMixBottom,
            LayoutId::ThrizenRows,
            LayoutId::TermfairColumns,
            LayoutId::ScrollerVertical,
            LayoutId::DwindleR90,
            LayoutId::DwindleR180,
            LayoutId::DwindleR270,
            LayoutId::DwindleMx,
            LayoutId::DwindleMy,
            LayoutId::DwindleMd,
            LayoutId::DwindleMa,
            LayoutId::EqualAreaR90,
            LayoutId::EqualAreaR180,
            LayoutId::EqualAreaR270,
            LayoutId::EqualAreaMx,
            LayoutId::EqualAreaMy,
            LayoutId::EqualAreaMd,
            LayoutId::EqualAreaMa,
            LayoutId::SpiralR90,
            LayoutId::SpiralR180,
            LayoutId::SpiralR270,
            LayoutId::SpiralMx,
            LayoutId::SpiralMy,
            LayoutId::SpiralMd,
            LayoutId::SpiralMa,
            LayoutId::CascadeDownLeft,
            LayoutId::CascadeUpRight,
            LayoutId::CascadeUpLeft,
            LayoutId::CascadeTileRight,
            LayoutId::CascadeTileTop,
            LayoutId::CascadeTileBottom,
            LayoutId::MosaicColumns,
            LayoutId::Spiral,
            LayoutId::VStack,
            LayoutId::HStack,
            LayoutId::TopTile,
            LayoutId::CenterWorkH,
            LayoutId::CornerTL,
            LayoutId::CornerTR,
            LayoutId::CornerBL,
            LayoutId::CornerBR,
            LayoutId::BottomTile,
        ]
    }
}

/// Geometry list for a single arrange pass.
pub type ArrangeResult = Vec<(usize, Rect)>;

/// Context passed to every layout algorithm.
pub struct ArrangeCtx<'a> {
    /// Available window area on the monitor.
    pub work_area: Rect,
    /// Tiled clients to arrange (indices into the compositor's client list).
    pub tiled: &'a [usize],
    /// Number of master windows.
    pub nmaster: u32,
    /// Master factor (fraction of width/height for the master area).
    pub mfact: f32,
    /// Gap config.
    pub gaps: &'a GapConfig,
    /// Scroller proportion for each client.
    pub scroller_proportions: &'a [f32],
    /// Default scroller proportion.
    pub default_scroller_proportion: f32,
    /// Position of the focused client inside `tiled`, when any.
    pub focused_tiled_pos: Option<usize>,
    /// Mango-style side margin used by scroller layouts.
    pub scroller_structs: i32,
    /// Keep the focused scroller client centered.
    pub scroller_focus_center: bool,
    /// Prefer centering when scrolling to another client.
    pub scroller_prefer_center: bool,
    /// Prefer edge overspread for first/last scroller clients.
    pub scroller_prefer_overspread: bool,
    /// Center-tile: with no stack windows the master area fills the
    /// whole width; otherwise it keeps its `mfact` width, centred.
    pub center_master_overspread: bool,
    /// Center-tile: with exactly one stack window keep the master
    /// centred (left side empty) instead of master-left / stack-right.
    pub center_when_single_stack: bool,
}
