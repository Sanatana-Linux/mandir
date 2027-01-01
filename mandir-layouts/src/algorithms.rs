use crate::{ArrangeCtx, ArrangeResult, GapConfig, Rect};

// ── Tile (master-stack, horizontal split) ────────────────────────────────────

pub fn tile(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }

    let wa = &ctx.work_area;
    let nm = ctx.nmaster as usize;
    let g = ctx.gaps;

    let oh = g.gappoh;
    let ov = g.gappov;
    // `ih` (gappih) is the *horizontal* inner gap — between the master
    // column and the stack column. `iv` (gappiv) is the *vertical* inner
    // gap — between windows stacked within a column. The old code used
    // `ih` for both, so an asymmetric gappih≠gappiv tiled wrong.
    let ih = g.gappih;
    let iv = g.gappiv;

    let mut result = Vec::with_capacity(n);

    let mfact = ctx.mfact;
    let master_count = nm.min(n);
    let stack_count = n.saturating_sub(master_count);

    let total_w = wa.width - 2 * oh;
    let total_h = wa.height - 2 * ov;

    let master_w = if stack_count > 0 {
        (total_w as f32 * mfact) as i32
    } else {
        total_w
    };
    let stack_w = total_w - master_w - if stack_count > 0 { ih } else { 0 };

    for (i, &idx) in ctx.tiled.iter().enumerate() {
        let rect = if i < master_count {
            let h = (total_h - (master_count - 1) as i32 * iv) / master_count as i32;
            let y = wa.y + ov + i as i32 * (h + iv);
            Rect::new(wa.x + oh, y, master_w, h)
        } else {
            let si = i - master_count;
            let h = (total_h - (stack_count - 1) as i32 * iv) / stack_count as i32;
            let y = wa.y + ov + si as i32 * (h + iv);
            Rect::new(wa.x + oh + master_w + ih, y, stack_w, h)
        };
        result.push((idx, rect));
    }
    result
}

// ── Right tile (stack left, master right) ────────────────────────────────────

pub fn right_tile(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }

    let wa = &ctx.work_area;
    let nm = ctx.nmaster as usize;
    let g = ctx.gaps;

    let oh = g.gappoh;
    let ov = g.gappov;
    // `ih` (gappih) is the *horizontal* inner gap between the stack and
    // master columns; `iv` (gappiv) is the *vertical* inner gap between
    // windows stacked within a column. This mirrors the fix made in
    // `tile()` — the old code used `ih` for the vertical stacking too, so
    // an asymmetric gappih≠gappiv tiled wrong (and gappiv had no effect).
    let ih = g.gappih;
    let iv = g.gappiv;

    let master_count = nm.min(n);
    let stack_count = n.saturating_sub(master_count);

    let total_w = wa.width - 2 * oh;
    let total_h = wa.height - 2 * ov;

    let master_w = if stack_count > 0 {
        (total_w as f32 * ctx.mfact) as i32
    } else {
        total_w
    };
    let stack_w = total_w - master_w - if stack_count > 0 { ih } else { 0 };

    let mut result = Vec::with_capacity(n);
    for (i, &idx) in ctx.tiled.iter().enumerate() {
        let rect = if i < master_count {
            let h = (total_h - (master_count - 1) as i32 * iv) / master_count as i32;
            let y = wa.y + ov + i as i32 * (h + iv);
            // No stack column → no inner gap to clear (caught by the
            // proptest containment invariant: a lone master drifted
            // `gappih` px past the work-area edge).
            let x = wa.x + oh + stack_w + if stack_count > 0 { ih } else { 0 };
            Rect::new(x, y, master_w, h)
        } else {
            let si = i - master_count;
            let h = (total_h - (stack_count - 1) as i32 * iv) / stack_count as i32;
            let y = wa.y + ov + si as i32 * (h + iv);
            Rect::new(wa.x + oh, y, stack_w, h)
        };
        result.push((idx, rect));
    }
    result
}

// ── Monocle (all windows maximised to work area) ─────────────────────────────

pub fn monocle(ctx: &ArrangeCtx) -> ArrangeResult {
    let wa = &ctx.work_area;
    let g = ctx.gaps;
    let rect = Rect::new(
        wa.x + g.gappoh,
        wa.y + g.gappov,
        wa.width - 2 * g.gappoh,
        wa.height - 2 * g.gappov,
    );
    ctx.tiled.iter().map(|&idx| (idx, rect)).collect()
}

// ── Grid ─────────────────────────────────────────────────────────────────────

pub fn grid(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }

    let wa = &ctx.work_area;
    let g = ctx.gaps;
    let oh = g.gappoh;
    let ov = g.gappov;
    let ih = g.gappih;
    let iv = g.gappiv;

    // Gaps are configured against a full monitor, but `grid` is also handed
    // narrow sub-areas by composite layouts (`tgmix` gives it whatever the
    // master column left over). Once the outer gaps exceed the area there is
    // no honest arrangement left, so clamp: a 1px window is cramped, a 0px
    // one is invisible and unclickable, and a negative one is nonsense.
    let total_w = (wa.width - 2 * oh).max(1);
    let total_h = (wa.height - 2 * ov).max(1);

    if n == 1 {
        let cw = ((total_w as f32 * 0.9) as i32).max(1);
        let ch = ((total_h as f32 * 0.9) as i32).max(1);
        return vec![(
            ctx.tiled[0],
            Rect::new(
                wa.x + oh + (total_w - cw) / 2,
                wa.y + ov + (total_h - ch) / 2,
                cw,
                ch,
            ),
        )];
    }

    // cols such that cols*cols >= n
    let mut cols = 1usize;
    while cols * cols < n {
        cols += 1;
    }
    let rows = if cols > 1 && (cols - 1) * cols >= n {
        cols - 1
    } else {
        cols
    };

    // Same clamp as above, now against the inner gaps: with enough columns
    // the dividers alone can consume the whole width.
    let cw = ((total_w - (cols - 1) as i32 * ih) / cols as i32).max(1);
    let ch = ((total_h - (rows - 1) as i32 * iv) / rows as i32).max(1);
    let overcols = n % cols;
    let dx = if overcols > 0 {
        (total_w - overcols as i32 * cw - (overcols - 1) as i32 * ih) / 2
    } else {
        0
    };

    let mut result = Vec::with_capacity(n);
    for (i, &idx) in ctx.tiled.iter().enumerate() {
        let col = i % cols;
        let row = i / cols;
        let extra_x = if overcols > 0 && i >= n - overcols {
            dx
        } else {
            0
        };
        let rect = Rect::new(
            wa.x + oh + col as i32 * (cw + ih) + extra_x,
            wa.y + ov + row as i32 * (ch + iv),
            cw,
            ch,
        );
        result.push((idx, rect));
    }
    result
}

// ── Deck (master + all-stack stacked) ────────────────────────────────────────

pub fn deck(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }

    let wa = &ctx.work_area;
    let g = ctx.gaps;
    let oh = g.gappoh;
    let ov = g.gappov;
    let ih = g.gappih;
    let iv = g.gappiv;

    let nm = (ctx.nmaster as usize).min(n);
    let stack_count = n.saturating_sub(nm);

    let total_w = wa.width - 2 * oh;
    let total_h = wa.height - 2 * ov;

    let mw = if stack_count > 0 {
        (total_w as f32 * ctx.mfact) as i32
    } else {
        total_w
    };
    let sw = total_w - mw - if stack_count > 0 { ih } else { 0 };

    let stack_rect = Rect::new(wa.x + oh + mw + ih, wa.y + ov, sw, total_h);

    let mut result = Vec::with_capacity(n);
    // Masters stack vertically with the inner gap between them (same as
    // `tile`); every stack member shares the one deck rect.
    stack_evenly(
        &ctx.tiled[..nm],
        wa.x + oh,
        wa.y + ov,
        mw,
        total_h,
        iv,
        &mut result,
    );
    for &idx in &ctx.tiled[nm..] {
        result.push((idx, stack_rect));
    }
    result
}

// ── Center tile ───────────────────────────────────────────────────────────────

/// Stack `idxs` top to bottom inside one column: horizontal position
/// (`x`, width `w`), vertical span `total_h` starting at `y0`, with `iv`
/// between consecutive windows. Running-remainder split so the last
/// window absorbs any rounding drift — the same inner-gap convention
/// `tile()` uses for its own columns. A no-op for an empty slice.
fn stack_evenly(
    idxs: &[usize],
    x: i32,
    y0: i32,
    w: i32,
    total_h: i32,
    iv: i32,
    out: &mut ArrangeResult,
) {
    let count = idxs.len();
    if count == 0 {
        return;
    }
    // Keep the requested gap when it fits, but shrink it when a dense stack
    // would otherwise extend beyond its assigned area and overlap the next
    // region. One pixel per window remains the minimum positive extent.
    let gap = if count > 1 {
        iv.min(((total_h - count as i32) / (count as i32 - 1)).max(0))
    } else {
        iv
    };
    let avail = (total_h - (count as i32 - 1) * gap).max(count as i32);
    let mut consumed = 0;
    for (i, &idx) in idxs.iter().enumerate() {
        let h = ((avail - consumed) / (count - i) as i32).max(1);
        out.push((idx, Rect::new(x, y0 + consumed + i as i32 * gap, w, h)));
        consumed += h;
    }
}

pub fn center_tile(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }

    let wa = &ctx.work_area;
    let g = ctx.gaps;
    let oh = g.gappoh;
    let ov = g.gappov;
    let ih = g.gappih;
    let iv = g.gappiv;

    let nm = (ctx.nmaster as usize).min(n);
    let stack_count = n.saturating_sub(nm);

    let total_w = wa.width - 2 * oh;
    let total_h = wa.height - 2 * ov;

    // mango: with no stack the master area fills the width only under
    // `center_master_overspread`; otherwise it keeps its mfact width,
    // centred. One stack window sits right of a master that is centred
    // (`center_when_single_stack`) or flush left.
    let overspread = stack_count == 0 && ctx.center_master_overspread;
    let master_w = if overspread {
        total_w
    } else {
        (total_w as f32 * ctx.mfact) as i32
    };
    let centered = match stack_count {
        0 => !overspread,
        1 => ctx.center_when_single_stack,
        _ => true,
    };

    let side_w = if centered {
        (total_w - master_w - 2 * ih) / 2
    } else if stack_count == 1 {
        total_w - master_w - ih
    } else {
        0
    };

    let left_count = stack_count / 2;

    let mut result = Vec::with_capacity(n);

    // master column (center)
    let master_x = wa.x + oh + if centered { side_w + ih } else { 0 };
    stack_evenly(
        &ctx.tiled[..nm],
        master_x,
        wa.y + ov,
        master_w,
        total_h,
        iv,
        &mut result,
    );

    // left stack
    stack_evenly(
        &ctx.tiled[nm..nm + left_count],
        wa.x + oh,
        wa.y + ov,
        side_w,
        total_h,
        iv,
        &mut result,
    );

    // right stack
    let rx = wa.x
        + oh
        + if centered {
            side_w + ih + master_w + ih
        } else {
            master_w + ih
        };
    stack_evenly(
        &ctx.tiled[nm + left_count..],
        rx,
        wa.y + ov,
        side_w,
        total_h,
        iv,
        &mut result,
    );

    result
}

// ── Scroller (horizontal scrolling layout) ───────────────────────────────────

pub fn scroller(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }

    let wa = &ctx.work_area;
    let g = ctx.gaps;
    let oh = g.gappoh;
    let ov = g.gappov;
    let ih = g.gappih;

    let total_h = (wa.height - 2 * ov).max(1);
    let default_prop = ctx.default_scroller_proportion;
    let side_margin = ctx.scroller_structs.max(0);
    let max_client_w = (wa.width - 2 * side_margin - ih).max(1);

    let widths: Vec<i32> = (0..n)
        .map(|i| {
            let prop = ctx
                .scroller_proportions
                .get(i)
                .copied()
                .unwrap_or(default_prop)
                .clamp(0.1, 1.0);
            ((max_client_w as f32) * prop).round().max(1.0) as i32
        })
        .collect();

    let mut x = wa.x + oh;
    let mut raw_x = Vec::with_capacity(n);
    for width in &widths {
        raw_x.push(x);
        x += *width + ih;
    }

    let focus_pos = ctx.focused_tiled_pos.filter(|&pos| pos < n).unwrap_or(0);
    let focus_w = widths[focus_pos];
    let focus_raw_x = raw_x[focus_pos];
    let visible_left = wa.x + side_margin;
    let visible_right = wa.x + wa.width - side_margin;
    let center_focused =
        n == 1 || ctx.scroller_focus_center || (ctx.scroller_prefer_center && n > 1);

    let desired_focus_x = if center_focused {
        wa.x + (wa.width - focus_w) / 2
    } else if ctx.scroller_prefer_overspread && focus_pos == 0 && n > 1 {
        visible_left
    } else if ctx.scroller_prefer_overspread && focus_pos + 1 == n && n > 1 {
        visible_right - focus_w
    } else if focus_raw_x < visible_left {
        visible_left
    } else if focus_raw_x + focus_w > visible_right {
        visible_right - focus_w
    } else {
        focus_raw_x
    };
    let shift = desired_focus_x - focus_raw_x;

    let mut result = Vec::with_capacity(n);

    for (i, &idx) in ctx.tiled.iter().enumerate() {
        result.push((
            idx,
            Rect::new(raw_x[i] + shift, wa.y + ov, widths[i], total_h),
        ));
    }
    result
}

// ── TgMix (tile master, grid stack) ──────────────────────────────────────────

pub fn tgmix(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }

    let nm = (ctx.nmaster as usize).min(n);
    if nm == n {
        return tile(ctx);
    }

    let wa = &ctx.work_area;
    let g = ctx.gaps;
    let oh = g.gappoh;
    let master_w = ((wa.width - 2 * oh) as f32 * ctx.mfact) as i32;

    // Each half re-insets its own outer gap (`tile` and `grid` both do,
    // from `oh`/`ov`), so the sub-areas handed to them must span the
    // *full* region including where that outer gap lands — otherwise the
    // seam between master and stack gets the outer gap applied twice
    // (`oh + gappih` instead of a single `gappih`).
    let master_wa = Rect::new(wa.x, wa.y, master_w + 2 * oh, wa.height);
    let stack_wa = Rect::new(
        wa.x + master_w + g.gappih,
        wa.y,
        wa.width - master_w - g.gappih,
        wa.height,
    );

    let master_props: Vec<f32> =
        ctx.scroller_proportions[..ctx.scroller_proportions.len().min(nm)].to_vec();
    let stack_props: Vec<f32> = if ctx.scroller_proportions.len() > nm {
        ctx.scroller_proportions[nm..].to_vec()
    } else {
        Vec::new()
    };
    let master_focus = ctx.focused_tiled_pos.filter(|&pos| pos < nm);
    let stack_focus = ctx
        .focused_tiled_pos
        .and_then(|pos| pos.checked_sub(nm))
        .filter(|&pos| pos < ctx.tiled.len().saturating_sub(nm));

    let master_ctx = ArrangeCtx {
        work_area: master_wa,
        tiled: &ctx.tiled[..nm],
        nmaster: ctx.nmaster,
        mfact: ctx.mfact,
        gaps: ctx.gaps,
        scroller_proportions: &master_props,
        default_scroller_proportion: ctx.default_scroller_proportion,
        focused_tiled_pos: master_focus,
        scroller_structs: ctx.scroller_structs,
        scroller_focus_center: ctx.scroller_focus_center,
        scroller_prefer_center: ctx.scroller_prefer_center,
        scroller_prefer_overspread: ctx.scroller_prefer_overspread,
        center_master_overspread: true,
        center_when_single_stack: false,
    };
    let stack_ctx = ArrangeCtx {
        work_area: stack_wa,
        tiled: &ctx.tiled[nm..],
        nmaster: 0,
        mfact: ctx.mfact,
        gaps: ctx.gaps,
        scroller_proportions: &stack_props,
        default_scroller_proportion: ctx.default_scroller_proportion,
        focused_tiled_pos: stack_focus,
        scroller_structs: ctx.scroller_structs,
        scroller_focus_center: ctx.scroller_focus_center,
        scroller_prefer_center: ctx.scroller_prefer_center,
        scroller_prefer_overspread: ctx.scroller_prefer_overspread,
        center_master_overspread: true,
        center_when_single_stack: false,
    };

    let mut result = tile(&master_ctx);
    result.extend(grid(&stack_ctx));
    result
}

// ── Floating (stacking desktop — positions set by the compositor) ────────────

/// Floating layout — the tiler produces nothing; every client keeps
/// its own `float_geom`. The compositor auto-floats tiled clients and
/// cascades their placement in `reconcile_floating_layout`, and the
/// existing float-apply pass in `arrange_monitor` writes `float_geom`
/// to `geom`.
pub fn floating(_ctx: &ArrangeCtx) -> ArrangeResult {
    vec![]
}

/// Stub for the `arrange()` dispatcher: like `Floating`, `Mosaic` produces
/// no tiled geometry — the compositor auto-floats governed clients and
/// packs them with [`mosaic_arrange`] in `reconcile_mosaic_layout`.
pub fn mosaic(_ctx: &ArrangeCtx) -> ArrangeResult {
    vec![]
}

/// One client Mosaic needs to place. `ideal` is the client's own requested
/// size (its committed geometry before Mosaic ever touched it) — the
/// practical stand-in for GNOME's proposed "ideal size" metadata, since no
/// protocol field for that exists; `min` / `max` come from the app's own
/// `xdg_toplevel.set_min_size` / `set_max_size` (a `window_rules.conf` rule
/// can also set them — see `MandirClient`). Either half of `ideal`, `min`,
/// or `max` may be `0` meaning "unconstrained on that axis". `id` is the
/// client's stable, monotonically-assigned identity (`MandirClient::id`) —
/// [`mosaic_overflow_client`] uses it to pick "the most recently opened
/// offending window", which `index` (just a position in the caller's
/// client list) can't tell you.
#[derive(Debug, Clone, Copy)]
pub struct MosaicClient {
    pub index: usize,
    pub id: u64,
    pub ideal: (i32, i32),
    pub min: (i32, i32),
    pub max: (i32, i32),
}

/// One client after ideal/min/max resolve to a concrete size, still
/// grouped into the shelf-flow rows [`pack_rows`] assigned it. Shared by
/// [`mosaic_arrange`] (which shrinks toward `min_h` and emits geometry) and
/// [`mosaic_overflow_client`] (which checks whether even `min_h` fits, with
/// no shrinking involved).
#[derive(Debug, Clone, Copy)]
struct MosaicSized {
    index: usize,
    w: i32,
    h: i32,
    min_h: i32,
}

/// Clamp every client's ideal size to its own min/max and to `work_area`
/// (inset by the *outer* gap — see [`mosaic_arrange`]'s doc comment on why
/// that inset matters), then shelf-flow them into rows: left-to-right,
/// wrapping to a new row when the next client would overflow the row's
/// width. Returns the gap-inset packing area alongside the rows so callers
/// don't have to recompute it.
fn pack_rows(
    work_area: Rect,
    gaps: &GapConfig,
    clients: &[MosaicClient],
) -> (Rect, Vec<Vec<MosaicSized>>) {
    let oh = gaps.gappoh.max(0);
    let ov = gaps.gappov.max(0);
    let area = Rect::new(
        work_area.x + oh,
        work_area.y + ov,
        (work_area.width - 2 * oh).max(0),
        (work_area.height - 2 * ov).max(0),
    );
    if clients.is_empty() || area.width <= 0 || area.height <= 0 {
        return (area, Vec::new());
    }

    let fallback_w = ((area.width as f32) * 0.42) as i32;
    let fallback_h = ((area.height as f32) * 0.55) as i32;
    let gx = gaps.gappih.max(0);

    // Cap width toward a target column count so a client whose `ideal`
    // width happens to be oversized (most commonly: it was captured while
    // the tag was still on `scroller`, where a single column often runs
    // 60-90% of the work area) can't unilaterally force every row down to
    // one column. Without this, `needed > area.width` trips on the very
    // second client every time, wasting the width that client didn't
    // actually need at the row's edges, and piling every window into one
    // tall column that the height-shrink pass below can't fully undo
    // without crushing everything past its own `min_height`. This is the
    // width-axis counterpart of that height-shrink pass — a ceiling, never
    // pushed below the client's own `min_width`, and never binding on a
    // client whose ideal width was already narrower than its share.
    let target_cols = (clients.len() as f32).sqrt().ceil().max(1.0) as i32;
    let max_col_w = if target_cols > 1 {
        ((area.width - gx * (target_cols - 1)) / target_cols).max(1)
    } else {
        area.width
    };

    let sized: Vec<MosaicSized> = clients
        .iter()
        .map(|c| {
            let (iw, ih) = c.ideal;
            let (min_w, min_h) = c.min;
            let (max_w, max_h) = c.max;
            let mut w = if iw > 0 { iw } else { fallback_w };
            let mut h = if ih > 0 { ih } else { fallback_h };
            if min_w > 0 {
                w = w.max(min_w);
            }
            if min_h > 0 {
                h = h.max(min_h);
            }
            if max_w > 0 {
                w = w.min(max_w);
            }
            if max_h > 0 {
                h = h.min(max_h);
            }
            let col_floor = if min_w > 0 { min_w.min(area.width) } else { 1 };
            w = w.min(max_col_w.max(col_floor));
            MosaicSized {
                index: c.index,
                w: w.clamp(1, area.width),
                h: h.clamp(1, area.height),
                min_h: min_h.clamp(1, area.height),
            }
        })
        .collect();

    // Masonry-style placement (same idea as GNOME-extension prior art —
    // tilingshell's `MasonryLayoutManager` — adapted from its
    // shortest-row heuristic to a sturdier best-fit one): each client
    // joins whichever *already-open* row has the most room left while
    // still fitting it, not just whichever row is currently being
    // filled. A strict left-to-right shelf fill only ever looks at the
    // last row, so once a wide client forces a wrap, an earlier
    // under-filled row stays that way forever even when a later,
    // narrower client would have completed it — exactly the "wasted
    // space at the edges" symptom this whole function exists to avoid.
    // Falls back to opening a new row only when nothing already open has
    // space.
    let mut rows: Vec<Vec<MosaicSized>> = Vec::new();
    let mut row_w: Vec<i32> = Vec::new();
    for s in sized {
        let mut best: Option<usize> = None;
        for (ri, &w) in row_w.iter().enumerate() {
            let needed = if w == 0 { s.w } else { w + gx + s.w };
            if needed <= area.width {
                best = match best {
                    Some(bi) if row_w[bi] >= w => Some(bi),
                    _ => Some(ri),
                };
            }
        }
        match best {
            Some(ri) => {
                row_w[ri] = if row_w[ri] == 0 {
                    s.w
                } else {
                    row_w[ri] + gx + s.w
                };
                rows[ri].push(s);
            }
            None => {
                row_w.push(s.w);
                rows.push(vec![s]);
            }
        }
    }
    (area, rows)
}

/// Whether `clients`, packed into `work_area` by [`pack_rows`], still don't
/// fit *even after every one shrinks to its own minimum height* — the point
/// past which [`mosaic_arrange`]'s shrink can't help anymore. GNOME's
/// "windows that don't fit move to a new workspace" trigger; mandir has a
/// fixed set of tags rather than infinite dynamic workspaces, so the caller
/// (`reconcile_mosaic_layout`) moves the offending client to an empty tag
/// instead of creating one.
///
/// Returns the `id` of the client to evict — the most recently opened one
/// (highest `MosaicClient::id`) among *all* of `clients`, not just the ones
/// in an overflowing row, so "which window gets bumped" stays simple and
/// predictable: whatever you opened last. `None` when everything fits (with
/// or without `mosaic_arrange`'s shrink).
pub fn mosaic_overflow_client(
    work_area: Rect,
    gaps: &GapConfig,
    clients: &[MosaicClient],
) -> Option<u64> {
    let (area, rows) = pack_rows(work_area, gaps, clients);
    if rows.is_empty() {
        return None;
    }
    let gy = gaps.gappiv.max(0);
    let floor_content_h: i32 = rows
        .iter()
        .map(|r| r.iter().map(|s| s.min_h).max().unwrap_or(0))
        .sum();
    let total_gap_h = gy * (rows.len() as i32 - 1).max(0);
    if floor_content_h + total_gap_h <= area.height {
        return None;
    }
    clients.iter().map(|c| c.id).max()
}

fn transposed_mosaic_inputs(
    work_area: Rect,
    gaps: &GapConfig,
    clients: &[MosaicClient],
) -> (Rect, GapConfig, Vec<MosaicClient>) {
    (
        Rect::new(work_area.x, work_area.y, work_area.height, work_area.width),
        GapConfig {
            gappih: gaps.gappiv,
            gappiv: gaps.gappih,
            gappoh: gaps.gappov,
            gappov: gaps.gappoh,
        },
        clients
            .iter()
            .map(|client| MosaicClient {
                ideal: (client.ideal.1, client.ideal.0),
                min: (client.min.1, client.min.0),
                max: (client.max.1, client.max.0),
                ..*client
            })
            .collect(),
    )
}

/// Column-oriented Mosaic, implemented as a physical 90° rotation of the
/// row packer so sizing constraints and gaps retain their axis semantics.
pub fn mosaic_arrange_columns(
    work_area: Rect,
    gaps: &GapConfig,
    clients: &[MosaicClient],
) -> ArrangeResult {
    let (transposed_area, transposed_gaps, transposed_clients) =
        transposed_mosaic_inputs(work_area, gaps, clients);
    mosaic_arrange(transposed_area, &transposed_gaps, &transposed_clients)
        .into_iter()
        .map(|(index, rect)| {
            let x = rect.x - transposed_area.x;
            let y = rect.y - transposed_area.y;
            (
                index,
                Rect::new(
                    work_area.x + work_area.width - y - rect.height,
                    work_area.y + x,
                    rect.height,
                    rect.width,
                ),
            )
        })
        .collect()
}

/// Overflow check for column-oriented Mosaic, using the same transposed
/// constraints and area as [`mosaic_arrange_columns`].
pub fn mosaic_overflow_client_columns(
    work_area: Rect,
    gaps: &GapConfig,
    clients: &[MosaicClient],
) -> Option<u64> {
    let (transposed_area, transposed_gaps, transposed_clients) =
        transposed_mosaic_inputs(work_area, gaps, clients);
    mosaic_overflow_client(transposed_area, &transposed_gaps, &transposed_clients)
}

/// Fixed size (logical px) of a `mosaic_overflow_stack` peek slot — big
/// enough to read as a distinct little window, small enough that several
/// can line up without eating the work area.
const STACK_PEEK_SIZE: i32 = 72;

/// Where the `stack_index`-th "stacked" overflow client sits when
/// `mosaic_overflow_stack` is on — PaperWM's `stackoverlay.js` alternative
/// to evicting to an empty tag (see `mosaic_overflow_client`'s doc
/// comment): instead of leaving the tag, an overflowing client shrinks to
/// a small, always-visible, always-clickable peek anchored to the work
/// area's bottom-right corner. `stack_index` 0 sits flush in the corner;
/// each subsequent index lines up to its left with one inner gap between,
/// so multiple stacked clients read as a fanned-out row of cards rather
/// than overlapping. Reused verbatim across reconcile passes with the
/// caller's own stable ordering (ascending client id) so the row never
/// reshuffles or leaves a gap as clients stack/un-stack.
pub fn mosaic_stack_peek_rect(work_area: Rect, gaps: &GapConfig, stack_index: i32) -> Rect {
    let oh = gaps.gappoh.max(0);
    let ov = gaps.gappov.max(0);
    let gx = gaps.gappih.max(0);
    let size = STACK_PEEK_SIZE
        .min(work_area.width.max(1))
        .min(work_area.height.max(1))
        .max(1);
    let right = work_area.x + work_area.width - oh;
    let bottom = work_area.y + work_area.height - ov;
    let x = (right - size - stack_index.max(0) * (size + gx)).max(work_area.x);
    let y = (bottom - size).max(work_area.y);
    Rect::new(x, y, size, size)
}

/// Shelf-pack `clients` into `work_area`: each client sized to its own
/// `ideal` (clamped to its `min`/`max`), laid left-to-right and centered
/// per row, wrapping to a new row when the next client wouldn't fit the
/// remaining width. If the stacked rows are taller than `work_area`, every
/// row shrinks toward each client's own `min_height` (never below it) —
/// GNOME's "as you open more windows, the existing windows move aside /
/// shrink to make room" from the Mosaic article.
///
/// This is a placement pass over the *whole* `work_area` — it does not try
/// to route around windows the user has manually moved. The caller (
/// `reconcile_mosaic_layout`) excludes anything the user positioned by hand
/// (`floated_by_layout == false`) from `clients` entirely, so those simply
/// keep whatever geometry they already have; only the auto-managed clients
/// passed in here get packed.
pub fn mosaic_arrange(
    work_area: Rect,
    gaps: &GapConfig,
    clients: &[MosaicClient],
) -> ArrangeResult {
    // Reserving the *outer* gap on every edge (done inside `pack_rows`) is
    // the same reasoning as `tile()` / `grid()` / every other layout: the
    // compositor draws a client's border *outside* `geom` (border frame =
    // geom expanded by `border_width` on each side; see
    // `render/rounded_border.rs`), so a client packed flush against
    // `work_area`'s own edge has its border bleed past that edge — at the
    // top, straight into the bar's exclusive zone, where the bar's own
    // surface then paints over it and the border line simply never shows.
    let (area, rows) = pack_rows(work_area, gaps, clients);
    if rows.is_empty() {
        return vec![];
    }
    let gx = gaps.gappih.max(0);
    let gy = gaps.gappiv.max(0);

    // If the stacked rows don't fit vertically, shrink every row's
    // *content* height by the same factor, clamped to each client's own
    // min height — a client that's already at its floor stays there and
    // the row (and everything below it) may still overflow slightly rather
    // than crush a window unusably small. The shrink factor is computed
    // against the height budget left over *after* reserving the (fixed,
    // never-shrunk) inter-row gaps — folding the gaps into the same ratio
    // as the content undercounts how much the content itself needs to
    // shrink by exactly the gap total, which is enough to overflow the
    // area by a few px on some row counts.
    let total_gap_h = gy * (rows.len() as i32 - 1).max(0);
    let content_budget = (area.height - total_gap_h).max(0);
    let natural_content_h: i32 = rows
        .iter()
        .map(|r| r.iter().map(|s| s.h).max().unwrap_or(0))
        .sum();
    let shrink = if natural_content_h > content_budget && natural_content_h > 0 {
        (content_budget as f32 / natural_content_h as f32).clamp(0.0, 1.0)
    } else {
        1.0
    };

    // Row heights first (needed both to emit geometry and to centre the
    // whole block vertically below), each clamped to its own min height.
    let row_heights: Vec<i32> = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|s| ((s.h as f32 * shrink) as i32).max(s.min_h))
                .max()
                .unwrap_or(0)
        })
        .collect();

    // Emit geometry: the whole stack of rows centred vertically when it
    // doesn't fill the work area — the article's windows "open in the
    // center of the screen", which for a single row (or a few, on a tall
    // monitor) means centred top-to-bottom too, not pinned to the top
    // edge with the leftover space dumped entirely below. Each row is
    // centred horizontally, and each client sized to its own (possibly
    // shrunk) height rather than stretched to match row-mates — a chat
    // window stays narrow-and-tall next to a wide, shorter PDF reader in
    // the same row.
    let total_block_h: i32 = row_heights.iter().sum::<i32>() + total_gap_h;
    let mut result = Vec::with_capacity(rows.iter().map(|r| r.len()).sum());
    let mut y = area.y + (area.height - total_block_h).max(0) / 2;
    for (row, &row_h) in rows.iter().zip(&row_heights) {
        let row_total_w: i32 =
            row.iter().map(|s| s.w).sum::<i32>() + gx * (row.len() as i32 - 1).max(0);
        let mut x = area.x + (area.width - row_total_w).max(0) / 2;
        for s in row {
            let h = ((s.h as f32 * shrink) as i32).max(s.min_h).min(row_h);
            result.push((s.index, Rect::new(x, y, s.w, h)));
            x += s.w + gx;
        }
        y += row_h + gy;
    }
    result
}

/// Cascade placement for the `floating` layout. Pure geometry — the
/// compositor calls this once per newly-auto-floated client to seed
/// its `float_geom`.
///
/// * `preferred` — the client's committed toplevel size, used only
///   when both dimensions are positive and it fits `work_area`;
///   otherwise the window opens at 60% of the work area.
/// * `min` / `max` — the client's size constraints (`0` = unset).
/// * `cascade_index` — how many floating clients were already placed
///   on this tag; each step shifts the window 32px down-right, the
///   diagonal wrapping as a unit before it would leave `work_area`.
pub fn place_floating_cascade(
    work_area: Rect,
    preferred: Option<(i32, i32)>,
    min: (i32, i32),
    max: (i32, i32),
    cascade_index: usize,
) -> Rect {
    const INSET: i32 = 24;
    const STEP: i32 = 32;

    // 1. Size.
    let fallback = (
        (work_area.width as f32 * 0.6) as i32,
        (work_area.height as f32 * 0.6) as i32,
    );
    let (mut w, mut h) = match preferred {
        Some((pw, ph)) if pw > 0 && ph > 0 && pw <= work_area.width && ph <= work_area.height => {
            (pw, ph)
        }
        _ => fallback,
    };
    if min.0 > 0 {
        w = w.max(min.0);
    }
    if min.1 > 0 {
        h = h.max(min.1);
    }
    if max.0 > 0 {
        w = w.min(max.0);
    }
    if max.1 > 0 {
        h = h.min(max.1);
    }
    w = w.clamp(1, work_area.width.max(1));
    h = h.clamp(1, work_area.height.max(1));

    // 2. Diagonal cascade, wrapping as a unit.
    let slack_x = (work_area.width - w - INSET).max(0);
    let slack_y = (work_area.height - h - INSET).max(0);
    let cycle = (slack_x.min(slack_y) / STEP).max(1);
    let offset = (cascade_index as i32 % cycle) * STEP;
    let mut x = work_area.x + INSET + offset;
    let mut y = work_area.y + INSET + offset;

    // 3. Clamp fully inside.
    x = x.min(work_area.x + work_area.width - w).max(work_area.x);
    y = y.min(work_area.y + work_area.height - h).max(work_area.y);

    Rect::new(x, y, w, h)
}

// ── Dwindle ───────────────────────────────────────────────────────────────────

pub fn dwindle(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }

    let wa = &ctx.work_area;
    let g = ctx.gaps;
    let oh = g.gappoh;
    let ov = g.gappov;
    let ih = g.gappih;
    let iv = g.gappiv;

    let mut rect = Rect::new(wa.x + oh, wa.y + ov, wa.width - 2 * oh, wa.height - 2 * ov);
    let mut result = Vec::with_capacity(n);

    for (i, &idx) in ctx.tiled.iter().enumerate() {
        if i == n - 1 {
            result.push((idx, rect));
            break;
        }
        let split_h = i % 2 == 0;
        if split_h {
            let half = (rect.width - ih) / 2;
            result.push((idx, Rect::new(rect.x, rect.y, half, rect.height)));
            rect = Rect::new(
                rect.x + half + ih,
                rect.y,
                rect.width - half - ih,
                rect.height,
            );
        } else {
            let half = (rect.height - iv) / 2;
            result.push((idx, Rect::new(rect.x, rect.y, rect.width, half)));
            rect = Rect::new(
                rect.x,
                rect.y + half + iv,
                rect.width,
                rect.height - half - iv,
            );
        }
    }
    result
}

// ── Extra layouts (awesomewm-inspired + exotics) ─────────────────────────────
//
// Added for mandir: `vstack`, `hstack`, `top_tile`, `thrizen`,
// `termfair`, `equalarea` (recursive longest-side BSP halving),
// `spiral` (fibonacci/golden recursive split), `cascade`,
// `cascade_tile`, `mstab`, `centerwork_h`. All honour the same
// contract as the layouts above: every tiled client placed exactly
// once, rects positive and inside the gap-inset work area. The
// cascade family and `mstab`'s tabbed stack overlap by design (they
// are excluded from the non-overlap proptest on purpose).

/// Side-by-side analogue of [`stack_evenly`]: `idxs` left to right in
/// one row of width `total_w` starting at `x0`, all at (`y`, `h`),
/// separated by `ih`.
fn row_evenly(
    idxs: &[usize],
    x0: i32,
    y: i32,
    total_w: i32,
    h: i32,
    ih: i32,
    out: &mut ArrangeResult,
) {
    let count = idxs.len();
    if count == 0 {
        return;
    }
    let avail = (total_w - (count as i32 - 1) * ih).max(count as i32);
    let mut consumed = 0;
    for (i, &idx) in idxs.iter().enumerate() {
        let w = ((avail - consumed) / (count - i) as i32).max(1);
        out.push((idx, Rect::new(x0 + consumed + i as i32 * ih, y, w, h)));
        consumed += w;
    }
}

/// Inner (gap-inset) area shared by the extra layouts.
fn inner_area(ctx: &ArrangeCtx) -> Rect {
    let wa = &ctx.work_area;
    let g = ctx.gaps;
    Rect::new(
        wa.x + g.gappoh,
        wa.y + g.gappov,
        (wa.width - 2 * g.gappoh).max(1),
        (wa.height - 2 * g.gappov).max(1),
    )
}

// Layout direction names refer to the axis of the split between windows:
// `vstack` has vertical splits (full-height columns side by side), `hstack`
// has horizontal splits (full-width rows). The dwl/mango port named them by
// the direction windows were stacked, which read backwards.
pub fn vstack(ctx: &ArrangeCtx) -> ArrangeResult {
    let mut out = Vec::with_capacity(ctx.tiled.len());
    let a = inner_area(ctx);
    row_evenly(
        ctx.tiled,
        a.x,
        a.y,
        a.width,
        a.height,
        ctx.gaps.gappih,
        &mut out,
    );
    out
}

pub fn hstack(ctx: &ArrangeCtx) -> ArrangeResult {
    let mut out = Vec::with_capacity(ctx.tiled.len());
    let a = inner_area(ctx);
    stack_evenly(
        ctx.tiled,
        a.x,
        a.y,
        a.width,
        a.height,
        ctx.gaps.gappiv,
        &mut out,
    );
    out
}

pub fn top_tile(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }
    let a = inner_area(ctx);
    let g = ctx.gaps;
    let nm = (ctx.nmaster as usize).min(n);
    let stack_count = n - nm;
    let master_h = if stack_count > 0 {
        ((a.height as f32 * ctx.mfact) as i32).max(1)
    } else {
        a.height
    };
    let mut out = Vec::with_capacity(n);
    row_evenly(
        &ctx.tiled[..nm],
        a.x,
        a.y,
        a.width,
        master_h,
        g.gappih,
        &mut out,
    );
    if stack_count > 0 {
        let sy = a.y + master_h + g.gappiv;
        let sh = (a.height - master_h - g.gappiv).max(1);
        stack_evenly(&ctx.tiled[nm..], a.x, sy, a.width, sh, g.gappiv, &mut out);
    }
    out
}

/// Which corner the master area sits in for [`corner_tile`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Master box in one corner, slaves filling the remaining L: a full-height
/// column beside the master plus a band under (or over) it. Half the slaves
/// (rounded up) go in the column, the rest in the band.
pub fn corner_tile(ctx: &ArrangeCtx, corner: MasterCorner) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }
    let a = inner_area(ctx);
    let g = ctx.gaps;
    let nm = (ctx.nmaster as usize).min(n);
    let stack = n - nm;

    let mw = if stack > 0 {
        ((a.width as f32 * ctx.mfact) as i32).clamp(1, a.width)
    } else {
        a.width
    };
    let mh = if stack > 0 {
        ((a.height as f32 * ctx.mfact) as i32).clamp(1, a.height)
    } else {
        a.height
    };
    let (mx, my) = match corner {
        MasterCorner::TopLeft => (a.x, a.y),
        MasterCorner::TopRight => (a.x + a.width - mw, a.y),
        MasterCorner::BottomLeft => (a.x, a.y + a.height - mh),
        MasterCorner::BottomRight => (a.x + a.width - mw, a.y + a.height - mh),
    };

    let mut out = Vec::with_capacity(n);
    stack_evenly(&ctx.tiled[..nm], mx, my, mw, mh, g.gappiv, &mut out);
    if stack == 0 {
        return out;
    }

    let left = matches!(corner, MasterCorner::TopLeft | MasterCorner::BottomLeft);
    let top = matches!(corner, MasterCorner::TopLeft | MasterCorner::TopRight);
    let col = Rect::new(
        if left { a.x + mw + g.gappih } else { a.x },
        a.y,
        (a.width - mw - g.gappih).max(1),
        a.height,
    );
    let band = Rect::new(
        if left { a.x } else { a.x + a.width - mw },
        if top { a.y + mh + g.gappiv } else { a.y },
        mw,
        (a.height - mh - g.gappiv).max(1),
    );

    let in_col = stack.div_ceil(2);
    stack_evenly(
        &ctx.tiled[nm..nm + in_col],
        col.x,
        col.y,
        col.width,
        col.height,
        g.gappiv,
        &mut out,
    );
    if stack > in_col {
        stack_evenly(
            &ctx.tiled[nm + in_col..],
            band.x,
            band.y,
            band.width,
            band.height,
            g.gappiv,
            &mut out,
        );
    }
    out
}

pub fn tile_tl(ctx: &ArrangeCtx) -> ArrangeResult {
    corner_tile(ctx, MasterCorner::TopLeft)
}

pub fn tile_tr(ctx: &ArrangeCtx) -> ArrangeResult {
    corner_tile(ctx, MasterCorner::TopRight)
}

pub fn tile_bl(ctx: &ArrangeCtx) -> ArrangeResult {
    corner_tile(ctx, MasterCorner::BottomLeft)
}

pub fn tile_br(ctx: &ArrangeCtx) -> ArrangeResult {
    corner_tile(ctx, MasterCorner::BottomRight)
}

pub fn bottom_tile(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }
    let a = inner_area(ctx);
    let g = ctx.gaps;
    let nm = (ctx.nmaster as usize).min(n);
    let stack_count = n - nm;
    let master_h = if stack_count > 0 {
        ((a.height as f32 * ctx.mfact) as i32).max(1)
    } else {
        a.height
    };
    let mut out = Vec::with_capacity(n);
    if stack_count > 0 {
        let sh = (a.height - master_h - g.gappiv).max(1);
        stack_evenly(&ctx.tiled[nm..], a.x, a.y, a.width, sh, g.gappiv, &mut out);
        row_evenly(
            &ctx.tiled[..nm],
            a.x,
            a.y + sh + g.gappiv,
            a.width,
            master_h,
            g.gappih,
            &mut out,
        );
    } else {
        row_evenly(
            &ctx.tiled[..nm],
            a.x,
            a.y,
            a.width,
            a.height,
            g.gappih,
            &mut out,
        );
    }
    out
}

pub fn thrizen(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }
    let a = inner_area(ctx);
    let g = ctx.gaps;
    let cols = n.min(3);
    let base = n / cols;
    let extra = n % cols;
    let mut out = Vec::with_capacity(n);
    let avail_w = (a.width - (cols as i32 - 1) * g.gappih).max(cols as i32);
    let mut consumed = 0;
    let mut start = 0;
    for c in 0..cols {
        let count = base + usize::from(c < extra);
        let w = ((avail_w - consumed) / (cols - c) as i32).max(1);
        stack_evenly(
            &ctx.tiled[start..start + count],
            a.x + consumed + c as i32 * g.gappih,
            a.y,
            w,
            a.height,
            g.gappiv,
            &mut out,
        );
        consumed += w;
        start += count;
    }
    out
}

pub fn termfair(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }
    let a = inner_area(ctx);
    let g = ctx.gaps;
    // Fair terminal grid: column count from the area aspect so cells
    // stay roughly square-ish; row counts balanced (differ by ≤1) and
    // every row spans the full width, so the last row stretches
    // instead of leaving a ragged hole.
    let aspect = (a.width.max(1) as f32) / (a.height.max(1) as f32);
    let mut cols = ((n as f32 * aspect).sqrt().ceil() as usize).clamp(1, n);
    if cols == 0 {
        cols = 1;
    }
    let rows = n.div_ceil(cols);
    let base = n / rows;
    let extra = n % rows;
    let avail_h = (a.height - (rows as i32 - 1) * g.gappiv).max(rows as i32);
    let mut out = Vec::with_capacity(n);
    let mut consumed = 0;
    let mut start = 0;
    for r in 0..rows {
        let count = base + usize::from(r < extra);
        let h = ((avail_h - consumed) / (rows - r) as i32).max(1);
        row_evenly(
            &ctx.tiled[start..start + count],
            a.x,
            a.y + consumed + r as i32 * g.gappiv,
            a.width,
            h,
            g.gappih,
            &mut out,
        );
        consumed += h;
        start += count;
    }
    out
}

/// Recursive splitter shared by `equalarea` (half split along the
/// longest axis) and `spiral` (golden-ratio split, alternating
/// axes). `depth` drives the spiral's axis alternation.
fn split_recursive(
    rect: Rect,
    idxs: &[usize],
    gaps: &GapConfig,
    golden: bool,
    depth: usize,
    out: &mut ArrangeResult,
) {
    if idxs.is_empty() {
        return;
    }
    if idxs.len() == 1 {
        out.push((idxs[0], rect));
        return;
    }
    let split_w = if golden {
        depth.is_multiple_of(2)
    } else {
        rect.width >= rect.height
    };
    let (first, second, gap) = if split_w {
        let frac = if golden { 0.618 } else { 0.5 };
        let avail = (rect.width - gaps.gappih).max(2);
        let w1 = (((avail as f32) * frac) as i32).clamp(1, avail - 1);
        (
            Rect::new(rect.x, rect.y, w1, rect.height),
            Rect::new(rect.x + w1 + gaps.gappih, rect.y, avail - w1, rect.height),
            gaps.gappih,
        )
    } else {
        let frac = if golden { 0.618 } else { 0.5 };
        let avail = (rect.height - gaps.gappiv).max(2);
        let h1 = (((avail as f32) * frac) as i32).clamp(1, avail - 1);
        (
            Rect::new(rect.x, rect.y, rect.width, h1),
            Rect::new(rect.x, rect.y + h1 + gaps.gappiv, rect.width, avail - h1),
            gaps.gappiv,
        )
    };
    let _ = gap;
    // First part takes the minority/majority share of *windows* the
    // same way it takes area, so window sizes stay balanced.
    let share = if golden {
        (idxs.len() as f32 * 0.618).round() as usize
    } else {
        idxs.len() / 2
    };
    let first_count = share.clamp(1, idxs.len() - 1);
    split_recursive(first, &idxs[..first_count], gaps, golden, depth + 1, out);
    split_recursive(second, &idxs[first_count..], gaps, golden, depth + 1, out);
}

pub fn equalarea(ctx: &ArrangeCtx) -> ArrangeResult {
    let mut out = Vec::with_capacity(ctx.tiled.len());
    split_recursive(inner_area(ctx), ctx.tiled, ctx.gaps, false, 0, &mut out);
    out
}

pub fn spiral(ctx: &ArrangeCtx) -> ArrangeResult {
    let mut out = Vec::with_capacity(ctx.tiled.len());
    split_recursive(inner_area(ctx), ctx.tiled, ctx.gaps, true, 0, &mut out);
    out
}

/// Diagonal-cascade geometry inside `area` for `count` windows.
fn cascade_in(area: Rect, count: usize, step_limit: i32) -> Vec<Rect> {
    if count == 0 {
        return vec![];
    }
    if count == 1 {
        return vec![area];
    }
    let steps = (count - 1) as i32;
    // Steps shrink as the window count grows so a window keeps at
    // least a third of the area on each axis.
    let step_x = step_limit.min(((area.width * 2 / 3) / steps).max(1));
    let step_y = (step_limit * 3 / 4).min(((area.height * 2 / 3) / steps).max(1));
    let w = (area.width - steps * step_x).max(1);
    let h = (area.height - steps * step_y).max(1);
    (0..count)
        .map(|i| Rect::new(area.x + i as i32 * step_x, area.y + i as i32 * step_y, w, h))
        .collect()
}

pub fn cascade(ctx: &ArrangeCtx) -> ArrangeResult {
    let rects = cascade_in(inner_area(ctx), ctx.tiled.len(), 32);
    ctx.tiled.iter().copied().zip(rects).collect()
}

pub fn cascade_tile(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }
    let a = inner_area(ctx);
    let g = ctx.gaps;
    let nm = (ctx.nmaster as usize).min(n);
    let stack_count = n - nm;
    let master_w = if stack_count > 0 {
        ((a.width as f32 * ctx.mfact) as i32).max(1)
    } else {
        a.width
    };
    let mut out = Vec::with_capacity(n);
    stack_evenly(
        &ctx.tiled[..nm],
        a.x,
        a.y,
        master_w,
        a.height,
        g.gappiv,
        &mut out,
    );
    if stack_count > 0 {
        let sx = a.x + master_w + g.gappih;
        let sw = (a.width - master_w - g.gappih).max(1);
        let area = Rect::new(sx, a.y, sw, a.height);
        for (idx, r) in ctx.tiled[nm..]
            .iter()
            .copied()
            .zip(cascade_in(area, stack_count, 24))
        {
            out.push((idx, r));
        }
    }
    out
}

/// Tabbed stack on the left and master on the right.
pub fn mstab_inverse(ctx: &ArrangeCtx) -> ArrangeResult {
    mstab_with_master_side(ctx, true)
}

/// Master on the left and tabbed stack on the right.
pub fn mstab(ctx: &ArrangeCtx) -> ArrangeResult {
    mstab_with_master_side(ctx, false)
}

fn mstab_with_master_side(ctx: &ArrangeCtx, master_on_right: bool) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }
    let a = inner_area(ctx);
    let g = ctx.gaps;
    let nm = (ctx.nmaster as usize).min(n);
    let stack_count = n - nm;
    let master_w = if nm == 0 {
        0
    } else if stack_count > 0 {
        ((a.width as f32 * ctx.mfact) as i32).max(1)
    } else {
        a.width
    };
    let mut out = Vec::with_capacity(n);
    let split = nm > 0 && stack_count > 0;
    let split_gap = if split { g.gappih } else { 0 };
    let stack_w = (a.width - master_w - split_gap).max(1);
    let master_x = if master_on_right && split {
        a.x + stack_w + split_gap
    } else {
        a.x
    };
    let stack_x = if master_on_right && nm > 0 {
        a.x
    } else if nm > 0 {
        a.x + master_w + split_gap
    } else {
        a.x
    };
    stack_evenly(
        &ctx.tiled[..nm],
        master_x,
        a.y,
        master_w,
        a.height,
        g.gappiv,
        &mut out,
    );
    if stack_count > 0 {
        // Tabbed stack: every slave shares one pane opposite the masters;
        // the tab strip is drawn over it.
        let rect = Rect::new(stack_x, a.y, stack_w, a.height);
        for &idx in &ctx.tiled[nm..] {
            out.push((idx, rect));
        }
    }
    out
}

pub fn centerwork_h(ctx: &ArrangeCtx) -> ArrangeResult {
    let n = ctx.tiled.len();
    if n == 0 {
        return vec![];
    }
    let a = inner_area(ctx);
    let g = ctx.gaps;
    let nm = (ctx.nmaster as usize).min(n);
    let stack_count = n - nm;
    if stack_count == 0 {
        let mut out = Vec::with_capacity(n);
        row_evenly(ctx.tiled, a.x, a.y, a.width, a.height, g.gappih, &mut out);
        return out;
    }
    let master_h = ((a.height as f32 * ctx.mfact) as i32).max(1);
    let rest = (a.height - master_h - 2 * g.gappiv).max(2);
    let top_h = (rest / 2).max(1);
    let bot_h = (rest - top_h).max(1);
    let master_y = a.y + top_h + g.gappiv;
    let mut out = Vec::with_capacity(n);
    let top_count = stack_count.div_ceil(2);
    row_evenly(
        &ctx.tiled[..nm],
        a.x,
        master_y,
        a.width,
        master_h,
        g.gappih,
        &mut out,
    );
    row_evenly(
        &ctx.tiled[nm..nm + top_count],
        a.x,
        a.y,
        a.width,
        top_h,
        g.gappih,
        &mut out,
    );
    row_evenly(
        &ctx.tiled[nm + top_count..],
        a.x,
        master_y + master_h + g.gappiv,
        a.width,
        bot_h,
        g.gappih,
        &mut out,
    );
    out
}

// ── Arrange dispatcher ────────────────────────────────────────────────────────

use crate::LayoutId;

#[derive(Clone, Copy)]
enum Orientation {
    R90,
    R180,
    R270,
    MirrorX,
    MirrorY,
    MirrorDiagonal,
    MirrorAntiDiagonal,
}

/// Run an existing layout in a transposed work area where needed, then map
/// its slots back into the monitor's work area. This preserves physical gap
/// sizes while making each orientation a true geometric rotation/reflection.
fn oriented(ctx: &ArrangeCtx, base: LayoutId, orientation: Orientation) -> ArrangeResult {
    let transposed = matches!(
        orientation,
        Orientation::R90
            | Orientation::R270
            | Orientation::MirrorDiagonal
            | Orientation::MirrorAntiDiagonal
    );
    let swapped_gaps;
    let rotated_area;
    let source_ctx = if transposed {
        swapped_gaps = GapConfig {
            gappih: ctx.gaps.gappiv,
            gappiv: ctx.gaps.gappih,
            gappoh: ctx.gaps.gappov,
            gappov: ctx.gaps.gappoh,
        };
        rotated_area = Rect::new(
            ctx.work_area.x,
            ctx.work_area.y,
            ctx.work_area.height,
            ctx.work_area.width,
        );
        ArrangeCtx {
            work_area: rotated_area,
            tiled: ctx.tiled,
            nmaster: ctx.nmaster,
            mfact: ctx.mfact,
            gaps: &swapped_gaps,
            scroller_proportions: ctx.scroller_proportions,
            default_scroller_proportion: ctx.default_scroller_proportion,
            focused_tiled_pos: ctx.focused_tiled_pos,
            scroller_structs: ctx.scroller_structs,
            scroller_focus_center: ctx.scroller_focus_center,
            scroller_prefer_center: ctx.scroller_prefer_center,
            scroller_prefer_overspread: ctx.scroller_prefer_overspread,
            center_master_overspread: ctx.center_master_overspread,
            center_when_single_stack: ctx.center_when_single_stack,
        }
    } else {
        // The locals are never read in this branch; initialize them so the
        // borrowed transposed context can share one call site below.
        swapped_gaps = *ctx.gaps;
        rotated_area = ctx.work_area;
        ArrangeCtx {
            work_area: ctx.work_area,
            tiled: ctx.tiled,
            nmaster: ctx.nmaster,
            mfact: ctx.mfact,
            gaps: &swapped_gaps,
            scroller_proportions: ctx.scroller_proportions,
            default_scroller_proportion: ctx.default_scroller_proportion,
            focused_tiled_pos: ctx.focused_tiled_pos,
            scroller_structs: ctx.scroller_structs,
            scroller_focus_center: ctx.scroller_focus_center,
            scroller_prefer_center: ctx.scroller_prefer_center,
            scroller_prefer_overspread: ctx.scroller_prefer_overspread,
            center_master_overspread: ctx.center_master_overspread,
            center_when_single_stack: ctx.center_when_single_stack,
        }
    };

    let area = ctx.work_area;
    arrange(base, &source_ctx)
        .into_iter()
        .map(|(idx, rect)| {
            let x = rect.x - rotated_area.x;
            let y = rect.y - rotated_area.y;
            let out = match orientation {
                Orientation::R90 => Rect::new(
                    area.x + area.width - y - rect.height,
                    area.y + x,
                    rect.height,
                    rect.width,
                ),
                Orientation::R180 => Rect::new(
                    area.x + area.width - x - rect.width,
                    area.y + area.height - y - rect.height,
                    rect.width,
                    rect.height,
                ),
                Orientation::R270 => Rect::new(
                    area.x + y,
                    area.y + area.height - x - rect.width,
                    rect.height,
                    rect.width,
                ),
                Orientation::MirrorX => Rect::new(
                    area.x + area.width - x - rect.width,
                    area.y + y,
                    rect.width,
                    rect.height,
                ),
                Orientation::MirrorY => Rect::new(
                    area.x + x,
                    area.y + area.height - y - rect.height,
                    rect.width,
                    rect.height,
                ),
                Orientation::MirrorDiagonal => {
                    Rect::new(area.x + y, area.y + x, rect.height, rect.width)
                }
                Orientation::MirrorAntiDiagonal => Rect::new(
                    area.x + area.width - y - rect.height,
                    area.y + area.height - x - rect.width,
                    rect.height,
                    rect.width,
                ),
            };
            (idx, out)
        })
        .collect()
}

pub fn arrange(layout: LayoutId, ctx: &ArrangeCtx) -> ArrangeResult {
    match layout {
        LayoutId::Tile => tile(ctx),
        LayoutId::RightTile => right_tile(ctx),
        LayoutId::Monocle => monocle(ctx),
        LayoutId::Grid => grid(ctx),
        LayoutId::GridColumns => oriented(ctx, LayoutId::Grid, Orientation::R90),
        LayoutId::Deck => deck(ctx),
        LayoutId::DeckRight => oriented(ctx, LayoutId::Deck, Orientation::MirrorX),
        LayoutId::DeckTop => oriented(ctx, LayoutId::Deck, Orientation::R90),
        LayoutId::DeckBottom => oriented(ctx, LayoutId::Deck, Orientation::R270),
        LayoutId::CenterTile => center_tile(ctx),
        LayoutId::Scroller => scroller(ctx),
        LayoutId::ScrollerVertical => oriented(ctx, LayoutId::Scroller, Orientation::R90),
        LayoutId::TgMix => tgmix(ctx),
        LayoutId::TgMixRight => oriented(ctx, LayoutId::TgMix, Orientation::MirrorX),
        LayoutId::TgMixTop => oriented(ctx, LayoutId::TgMix, Orientation::R90),
        LayoutId::TgMixBottom => oriented(ctx, LayoutId::TgMix, Orientation::R270),
        LayoutId::Dwindle => dwindle(ctx),
        LayoutId::DwindleR90 => oriented(ctx, LayoutId::Dwindle, Orientation::R90),
        LayoutId::DwindleR180 => oriented(ctx, LayoutId::Dwindle, Orientation::R180),
        LayoutId::DwindleR270 => oriented(ctx, LayoutId::Dwindle, Orientation::R270),
        LayoutId::DwindleMx => oriented(ctx, LayoutId::Dwindle, Orientation::MirrorX),
        LayoutId::DwindleMy => oriented(ctx, LayoutId::Dwindle, Orientation::MirrorY),
        LayoutId::DwindleMd => oriented(ctx, LayoutId::Dwindle, Orientation::MirrorDiagonal),
        LayoutId::DwindleMa => oriented(ctx, LayoutId::Dwindle, Orientation::MirrorAntiDiagonal),
        LayoutId::Floating => floating(ctx),
        LayoutId::Mosaic => mosaic(ctx),
        LayoutId::MosaicColumns => mosaic(ctx),
        LayoutId::Cascade => cascade(ctx),
        LayoutId::CascadeDownLeft => oriented(ctx, LayoutId::Cascade, Orientation::MirrorX),
        LayoutId::CascadeUpRight => oriented(ctx, LayoutId::Cascade, Orientation::MirrorY),
        LayoutId::CascadeUpLeft => oriented(ctx, LayoutId::Cascade, Orientation::R180),
        LayoutId::CascadeTile => cascade_tile(ctx),
        LayoutId::CascadeTileRight => oriented(ctx, LayoutId::CascadeTile, Orientation::MirrorX),
        LayoutId::CascadeTileTop => oriented(ctx, LayoutId::CascadeTile, Orientation::R90),
        LayoutId::CascadeTileBottom => oriented(ctx, LayoutId::CascadeTile, Orientation::R270),
        LayoutId::Thrizen => thrizen(ctx),
        LayoutId::ThrizenRows => oriented(ctx, LayoutId::Thrizen, Orientation::R90),
        LayoutId::EqualArea => equalarea(ctx),
        LayoutId::EqualAreaR90 => oriented(ctx, LayoutId::EqualArea, Orientation::R90),
        LayoutId::EqualAreaR180 => oriented(ctx, LayoutId::EqualArea, Orientation::R180),
        LayoutId::EqualAreaR270 => oriented(ctx, LayoutId::EqualArea, Orientation::R270),
        LayoutId::EqualAreaMx => oriented(ctx, LayoutId::EqualArea, Orientation::MirrorX),
        LayoutId::EqualAreaMy => oriented(ctx, LayoutId::EqualArea, Orientation::MirrorY),
        LayoutId::EqualAreaMd => oriented(ctx, LayoutId::EqualArea, Orientation::MirrorDiagonal),
        LayoutId::EqualAreaMa => {
            oriented(ctx, LayoutId::EqualArea, Orientation::MirrorAntiDiagonal)
        }
        LayoutId::Termfair => termfair(ctx),
        LayoutId::TermfairColumns => oriented(ctx, LayoutId::Termfair, Orientation::R90),
        LayoutId::Mstab => mstab(ctx),
        LayoutId::MstabInverse => mstab_inverse(ctx),
        LayoutId::MstabTop => oriented(ctx, LayoutId::Mstab, Orientation::R90),
        LayoutId::MstabBottom => oriented(ctx, LayoutId::Mstab, Orientation::R270),
        LayoutId::Spiral => spiral(ctx),
        LayoutId::SpiralR90 => oriented(ctx, LayoutId::Spiral, Orientation::R90),
        LayoutId::SpiralR180 => oriented(ctx, LayoutId::Spiral, Orientation::R180),
        LayoutId::SpiralR270 => oriented(ctx, LayoutId::Spiral, Orientation::R270),
        LayoutId::SpiralMx => oriented(ctx, LayoutId::Spiral, Orientation::MirrorX),
        LayoutId::SpiralMy => oriented(ctx, LayoutId::Spiral, Orientation::MirrorY),
        LayoutId::SpiralMd => oriented(ctx, LayoutId::Spiral, Orientation::MirrorDiagonal),
        LayoutId::SpiralMa => oriented(ctx, LayoutId::Spiral, Orientation::MirrorAntiDiagonal),
        LayoutId::VStack => vstack(ctx),
        LayoutId::HStack => hstack(ctx),
        LayoutId::TopTile => top_tile(ctx),
        LayoutId::CenterWorkH => centerwork_h(ctx),
        LayoutId::CornerTL => tile_tl(ctx),
        LayoutId::CornerTR => tile_tr(ctx),
        LayoutId::CornerBL => tile_bl(ctx),
        LayoutId::CornerBR => tile_br(ctx),
        LayoutId::BottomTile => bottom_tile(ctx),
        LayoutId::Overview => monocle(ctx), // overview handled elsewhere
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GapConfig;

    #[test]
    fn scroller_centers_the_focused_client() {
        let gaps = GapConfig {
            gappih: 8,
            gappiv: 8,
            gappoh: 8,
            gappov: 8,
        };
        let tiled = [10, 11, 12];
        let proportions = [0.8, 0.8, 0.8];
        let ctx = ArrangeCtx {
            work_area: Rect::new(0, 0, 1000, 600),
            tiled: &tiled,
            nmaster: 1,
            mfact: 0.55,
            gaps: &gaps,
            scroller_proportions: &proportions,
            default_scroller_proportion: 0.8,
            focused_tiled_pos: Some(2),
            scroller_structs: 24,
            scroller_focus_center: true,
            scroller_prefer_center: true,
            scroller_prefer_overspread: false,
            center_master_overspread: true,
            center_when_single_stack: false,
        };

        let arranged = scroller(&ctx);
        let focused = arranged.iter().find(|(idx, _)| *idx == 12).unwrap().1;
        assert!(focused.x >= 0);
        assert!(focused.x + focused.width <= 1000);
        assert!(((focused.x + focused.width / 2) - 500).abs() <= 1);
    }

    /// Asymmetric inner gaps: horizontal (`gappih`) separates the master
    /// column from the stack; vertical (`gappiv`) separates the windows
    /// stacked within the stack column. They must not be conflated.
    const ASYM: GapConfig = GapConfig {
        gappih: 10,
        gappiv: 20,
        gappoh: 0,
        gappov: 0,
    };

    fn ctx<'a>(tiled: &'a [usize], gaps: &'a GapConfig, nmaster: u32) -> ArrangeCtx<'a> {
        ArrangeCtx {
            work_area: Rect::new(0, 0, 1000, 600),
            tiled,
            nmaster,
            mfact: 0.5,
            gaps,
            scroller_proportions: &[],
            default_scroller_proportion: 0.8,
            focused_tiled_pos: None,
            scroller_structs: 0,
            scroller_focus_center: false,
            scroller_prefer_center: false,
            scroller_prefer_overspread: false,
            center_master_overspread: true,
            center_when_single_stack: false,
        }
    }

    /// Regression, found by the 200k-case proptest soak on 2026-07-20.
    ///
    /// `tgmix` hands `grid` whatever the master column leaves over. At
    /// mfact 0.89 on an 800px-wide area that stack is a sliver, and grid
    /// then lays 7 clients out in 3 columns: with the outer + inner gaps
    /// eating nearly every pixel, an off-by-one in the cell-width maths
    /// truncated the cell to **zero** and the windows became invisible and
    /// unclickable. `grid` now clamps every cell dimension to at least 1px,
    /// and `tgmix` no longer double-applies the outer gap at the seam — so
    /// even a squeezed stack lands real, clickable cells.
    #[test]
    fn grid_cells_stay_positive_when_gaps_exceed_a_narrow_area() {
        let gaps = GapConfig {
            gappih: 20,
            gappiv: 0,
            gappoh: 23,
            gappov: 0,
        };
        let tiled: Vec<usize> = (0..8).collect();
        let mut ctx = ctx(&tiled, &gaps, 1);
        ctx.work_area = Rect::new(0, 0, 800, 600);
        ctx.mfact = 0.89;

        let arranged = tgmix(&ctx);
        assert_eq!(arranged.len(), 8);
        for (idx, rect) in &arranged {
            assert!(
                rect.width > 0 && rect.height > 0,
                "idx {idx} got a degenerate {}x{} rect",
                rect.width,
                rect.height
            );
        }
    }

    /// The same squeeze applied directly to `grid`: an area narrower than
    /// its own outer gaps must still produce usable rects rather than
    /// negative ones.
    #[test]
    fn grid_survives_an_area_smaller_than_its_outer_gaps() {
        let gaps = GapConfig {
            gappih: 20,
            gappiv: 20,
            gappoh: 40,
            gappov: 40,
        };
        let tiled: Vec<usize> = (0..5).collect();
        let mut ctx = ctx(&tiled, &gaps, 1);
        ctx.work_area = Rect::new(0, 0, 50, 50);

        for (idx, rect) in grid(&ctx) {
            assert!(
                rect.width > 0 && rect.height > 0,
                "idx {idx} got a degenerate {}x{} rect",
                rect.width,
                rect.height
            );
        }
    }

    #[test]
    fn tile_uses_horizontal_gap_between_columns_and_vertical_within_a_column() {
        // 1 master + 2 stack.
        let tiled = [0usize, 1, 2];
        let r = tile(&ctx(&tiled, &ASYM, 1));
        let master = r[0].1;
        let stack0 = r[1].1;
        let stack1 = r[2].1;
        // Master↔stack separation is horizontal → gappih.
        assert_eq!(stack0.x - (master.x + master.width), ASYM.gappih);
        // Within the stack column, the two windows are separated
        // vertically → gappiv.
        assert_eq!(stack1.y - (stack0.y + stack0.height), ASYM.gappiv);
    }

    #[test]
    fn grid_keeps_column_and_row_gaps_distinct() {
        // 4 windows → 2×2 grid.
        let tiled = [0usize, 1, 2, 3];
        let r = grid(&ctx(&tiled, &ASYM, 1));
        // Indices 0,1 share a row (cols=2): horizontal gap = gappih.
        assert_eq!(r[1].1.x - (r[0].1.x + r[0].1.width), ASYM.gappih);
        // Indices 0,2 share a column: vertical gap = gappiv.
        assert_eq!(r[2].1.y - (r[0].1.y + r[0].1.height), ASYM.gappiv);
    }

    #[test]
    fn right_tile_uses_horizontal_gap_between_columns_and_vertical_within_a_column() {
        // Regression: right_tile used gappih for the vertical stacking too
        // (and never read gappiv), so an asymmetric gappih≠gappiv tiled wrong.
        let tiled = [0usize, 1, 2]; // 1 master (right) + 2 stack (left).
        let r = right_tile(&ctx(&tiled, &ASYM, 1));
        let master = r[0].1;
        let stack0 = r[1].1;
        let stack1 = r[2].1;
        // Stack column ↔ master column separation is horizontal → gappih.
        assert_eq!(master.x - (stack0.x + stack0.width), ASYM.gappih);
        // Two stack windows stacked vertically → gappiv.
        assert_eq!(stack1.y - (stack0.y + stack0.height), ASYM.gappiv);
    }
}
