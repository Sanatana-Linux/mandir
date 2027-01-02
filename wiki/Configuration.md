# Configuration

mandir reads `~/.config/mandir/config.conf` — plain `key = value`, hot-reloadable
with `mctl reload` (or `Super+Ctrl+R`). Everything has a sane built-in default,
so you only set what you want to change.

```bash
mctl reload          # re-read the config in place — no logout
mctl check-config    # validate offline; exits 1 on any error (unknown keys,
                     # regex errors, duplicate/shadowed binds, include loops)
mctl actions --verbose   # the always-current dispatch-action catalogue
```

> **Full annotated reference:** every knob with inline commentary lives at
> <https://sanatana-linux.github.io/mandir/config-reference/>, rendered from
> [`mandir/src/config.example.conf`](https://github.com/Sanatana-Linux/mandir/blob/main/mandir/src/config.example.conf)
> (also installed at `/usr/share/doc/mandir/config.example.conf`). This page
> is the structured guide to the high-traffic options.

## Includes & multi-file configs

```ini
include = keybinds.conf                 # single file
include = rules.conf
source  = ~/.config/mandir/conf.d/*.conf # glob, lex order
```

`mctl reload` re-reads the entire tree.

## Layouts

mandir ships **11 layouts** — 9 partition-style tiling algorithms plus
**floating** and **mosaic** for non-partition desktops — and a separate
zoom-out **overview** mode; each tag remembers its own choice. Set one with
`setlayout <name>`, or cycle with `switch_layout`.

| `setlayout` name | Layout | Description |
| --- | --- | --- |
| `tile` | Tile | dwm classic — master + stack |
| `scroller` | Scroller | PaperWM-style horizontal column scroller (the default) |
| `grid` | Grid | equal-area grid |
| `monocle` | Monocle | one window fills the area; siblings hidden |
| `deck` | Deck | master + stacked tabs |
| `center_tile` | Center tile | master centred, stacks left + right |
| `right_tile` | Right tile | master pane on the right |
| `tgmix` | TG-mix | tile / grid hybrid |
| `dwindle` | Dwindle | recursive split (Hyprland default) |
| `floating` | Floating | classic stacking desktop — windows auto-float with a cascade |
| `mosaic` | Mosaic | [GNOME's content-aware self-arranging concept](https://blogs.gnome.org/tbernard/2023/07/26/rethinking-window-management/) — windows keep their own size, drag one onto another to swap, overflow moves to an empty tag |
| `overview` | Overview | zoom-out of all tags — usually via `toggle_overview` |

```ini
default_layout = mstab             # any tag without a tagrule uses this
# Unset = every LayoutId::all_tileable() layout; set a subset to restrict
#circle_layout  = scroller, tile, center_tile, grid, deck, monocle, dwindle

bind = super, t, setlayout, tile   # set the current tag's layout
bind = super, e, switch_layout     # cycle circle_layout
tagrule = id:9, layout_name:monocle
```

Per-tag precedence: **`taglayout` > `tagrule layout_name` > `default_layout`**.
A manual `setlayout` is never clobbered by a reload.

### Master / stack tuning

| Key | Default | Meaning |
| --- | --- | --- |
| `default_mfact` | `0.55` | master pane fraction (0.05–0.95) |
| `default_nmaster` | `1` | windows in the master area |
| `new_is_master` | `0` | `1` = new windows take the master slot |
| `center_master_overspread` | `0` | center_tile: master may overrun the stacks |
| `center_when_single_stack` | `1` | center_tile: centre master with one stack |

```ini
bind = super,       i, incnmaster, +1
bind = super,       d, incnmaster, -1
bind = super,       h, setmfact,   -0.05
bind = super,       l, setmfact,   +0.05
bind = super,       g, togglegaps
bind = super+shift, g, incgaps,    +4
```

### Scroller options

| Key | Default | Meaning |
| --- | --- | --- |
| `scroller_structs` | `24` | internal ring-buffer capacity |
| `scroller_default_proportion` | `0.900` | column width when ≥2 columns are visible |
| `scroller_default_proportion_single` | `0.900` | width when one column shows |
| `scroller_ignore_proportion_single` | `0` | ignore the `*_single` value |
| `scroller_focus_center` | `1` | auto-centre the focused column |
| `scroller_prefer_center` | `1` | open new columns near the focused one |
| `scroller_prefer_overspread` | `0` | let columns exceed the monitor width |
| `edge_scroller_pointer_focus` | `0` | edge pointer scrolls + re-focuses |
| `scroller_proportion_preset` | `1.000, 0.800, 0.618, 0.500` | `switch_proportion_preset` cycle (Φ = 0.618) |

```ini
bind = super, r, set_proportion, 0.618
bind = super, p, switch_proportion_preset
```

## Dispatch actions

Bind these to a key (`bind`), button (`mousebind`), or gesture
(`gesturebind`), or run them live with `mctl dispatch <action> [args]`.
Comma-separated aliases are interchangeable. Generated from the action
catalogue — the same source as `mctl actions --verbose` — and checked by a
test, so every action mandir accepts is listed.

<!-- BEGIN dispatch-actions: generated from mandir-config/src/actions.rs by `just docs-actions`; do not edit by hand -->

### Workspaces

| Action | Arg | Description |
| --- | --- | --- |
| `workspace_view`, `view` | `<MASK>` | Switch both monitors to one workspace by bitmask. Pressing the same workspace twice toggles to the previously active workspace when `view_current_to_back = 1`. Mask is 1&lt;&lt;(workspace-1). |
| `toggleview` | `<MASK>` | Legacy alias of `workspace_view`: there is no union view. Pressing the currently viewed workspace returns to the previous one. |
| `workspace_view_on`, `viewon`, `view_on`, `view-on` | `<MONITOR> <MASK>` | Switch every monitor to the selected workspace. The monitor argument selects which monitor's previous-workspace history is used when the current workspace is requested again. |
| `move_to_workspace`, `tag`, `tagsilent` | `<MASK>` | Move the focused window to a workspace; user stays on the current workspace. Moves only the focused window. Use `move_to_workspace_and_view` to follow it to the destination. |
| `move_to_workspace_and_view`, `tagview`, `tag_view`, `tag-view`, `movetagview` | `<MASK>` | Move the focused window AND switch to its workspace (Hyprland follow). |
| `toggle_client_workspace`, `toggletag` | `<MASK>` | Legacy alias of `move_to_workspace`: a window has one home workspace. |
| `workspace_all`, `tagall` |  | No-op: the compositor shows exactly one workspace at a time. |
| `workspace_previous`, `viewtoleft`, `viewtoleft_have_client` |  | Switch every monitor to the previous occupied workspace. |
| `workspace_next`, `viewtoright`, `viewtoright_have_client` |  | Switch every monitor to the next occupied workspace. |
| `workspace_back`, `viewback` |  | Go back to the previously viewed workspace. Restores global workspace history. Equivalent to pressing the current workspace's own `view` bind again. |
| `workspace_insert`, `view_insert` | <code>&lt;prev&#124;next&gt;</code> | Switch to the adjacent workspace or insert an empty workspace. Ported from mango 0.16.1. If the neighbouring workspace already has windows, a new empty workspace is inserted before (`prev`) or after (`next`) the current one — every later workspace's clients and layout state shift up by one — and you land on it. No-op if there is no room to shift into. |
| `move_workspace_previous`, `tagtoleft` |  | Move the focused window to the previous workspace. |
| `move_workspace_next`, `tagtoright` |  | Move the focused window to the next workspace. |
| `set_workspace`, `settagset` | `<MASK>` | Set the globally active workspace by bitmask. Workspace N is bit `1 << (N-1)`. Arg 2 nonzero writes the inactive history slot on every monitor. Low-level — `view` is the usual verb. |
| `set_client_workspace`, `setclienttags` | `<AND-MASK> <XOR-MASK>` | Rewrite the focused window's workspace assignment. Low-level bit operation behind workspace assignment. Exactly one workspace is retained; zero or multiple bits are rejected. |

### Focus

| Action | Arg | Description |
| --- | --- | --- |
| `focusstack` | <code>&lt;DIRECTION&#124;stack_next&#124;stack_prev&gt;</code> | Cycle keyboard focus through the stack: next (1) / previous (-1). The direction may be a signed integer or one of `left right up down prev next` (left/up = previous). `stack_next` / `stack_prev` cycle the same way but skip the master area in master-stack layouts (tile, right_tile, deck, center_tile, tgmix). |
| `focusdir` | <code>&lt;left&#124;right&#124;up&#124;down&gt;</code> | Focus the nearest window in a direction. Spatial, like mango: monocle steps the stack on left/right. At the edge `focus_cross_tag` jumps to the nearest occupied tag, else `focus_cross_monitor` to the adjacent monitor (which also lets the search include other monitors). A numeric argument cycles the stack like `focusstack`. |
| `focuslast`, `focus_last`, `focus-last` |  | Toggle focus back to the previously-focused window on this monitor. dwl's `focuslast`: jumps to the window you were on before the current one; press again to return. No-op when there is no prior window, or it has since closed or left the workspace. |
| `focus_window_or_workspace`, `focuswindoworworkspace` | `<DIRECTION>` | Focus the window in a direction, or switch to the adjacent workspace if there is none that way. Spatial directional focus with an edge fallback (mango 0.15.5): if a window lies `left`/`right`/`up`/`down` of the focused one it gains focus; otherwise the compositor views the previous tag (left/up) or next tag (right/down). Unlike `focusdir` (which cycles the stack and never runs out), this uses true geometry so it can fall through at a workspace edge. |
| `exchange_client`, `smartmovewin` | `<DIRECTION>` | Swap the focused window with the next/previous one in stacking order. Despite the `<DIRECTION>` argument this is list-order cycling (`direction_arg` collapses left/up to prev, right/down to next), not true spatial neighbour selection — see `move_client` for that. |
| `move_client` | `<DIRECTION>` | Move the focused window toward a direction, displacing its neighbour. True spatial neighbour selection (same geometry `focus_window_or_workspace` uses), unlike `exchange_client`'s list-order cycling. Removes the focused window from its slot in the layout's client order and re-inserts it next to the neighbour in that direction, shifting whatever was in between — every mandir layout (dwindle included) derives its geometry purely from that order, so one reorder covers all of them. No-op on a floating/fullscreen focus or when there's no neighbour that way (mango 0.17 port, c844a107; no cross-monitor edge case — mandir has no directional monitor-selection primitive to jump through). |
| `focusmon` | `<DIRECTION>` | Move keyboard focus to another monitor. Direction: left/right/up/down or 1/-1. |
| `zoom` |  | Promote the focused window to the layout's master slot (dwm zoom). |
| `focuswindow`, `activatewindow`, `focusclient` | `<INDEX>` | Focus a window by its positional index (arg 1). The index is the client's slot in the state snapshot's `clients` array. Racy if a window closes between the snapshot and the dispatch — prefer `focuswindowid`. |
| `focuswindowid` | `<ID>` | Focus a window by its stable, session-monotonic id (arg 1). Race-free variant of `focuswindow` — the id doesn't shift when another window closes. |
| `mru_next`, `mruwindow` | `<SCOPE> <FILTER>` | Cycle forward through the most-recently-used window stack (niri Super+Tab). Arg 1 = scope (`all` / `output` / `workspace`), arg 2 = filter (`all` / `appid`). Release the modifier to commit the pick. |
| `mru_prev` | `<SCOPE> <FILTER>` | Cycle backward through the most-recently-used window stack. Same scope / filter args as `mru_next`. |

### Layout

| Action | Arg | Description |
| --- | --- | --- |
| `setlayout` | `<NAME>` | Switch the current workspace's layout on the focused monitor. Names: tile, right_tile, top_tile, bottom_tile, scroller, scroller_vertical, grid, grid_columns, monocle, deck, deck_right, deck_top, deck_bottom, center_tile, centerwork_h, tgmix, tgmix_right, tgmix_top, tgmix_bottom, dwindle, dwindle_r90, dwindle_r180, dwindle_r270, dwindle_mx, dwindle_my, dwindle_md, dwindle_ma, floating, mosaic, mosaic_columns, cascade, cascade_down_left, cascade_up_right, cascade_up_left, cascade_tile, cascade_tile_right, cascade_tile_top, cascade_tile_bottom, thrizen, thrizen_rows, equalarea, equalarea_r90, equalarea_r180, equalarea_r270, equalarea_mx, equalarea_my, equalarea_md, equalarea_ma, termfair, termfair_columns, mstab, mstab_inverse, mstab_top, mstab_bottom, spiral, spiral_r90, spiral_r180, spiral_r270, spiral_mx, spiral_my, spiral_md, spiral_ma, vstack, hstack, corner_tl, corner_tr, corner_bl, corner_br. |
| `switch_layout` |  | Cycle through the `circle_layout` config list (-1 arg = previous). |
| `setlayoutindex` | `<INDEX>` | Switch the current workspace's layout by 0-based index (arg 1). Same index space as `mctl layout <N>` and the `layouts` array in the state snapshot. `setlayout <name>` is more stable across config changes. |
| `setlayoutindexon`, `setlayout_index_on` | `<MONITOR> <INDEX>` | Switch the named output's current workspace layout by 0-based index. Per-monitor `setlayoutindex`: used by each monitor's layout menu so switching a layout on one output leaves the others untouched. |
| `incnmaster` | `<DELTA>` | Change the master-slot count (+1 / -1) for the current workspace. |
| `setmfact` | `<DELTA>` | Adjust the master factor for the current workspace (e.g. 0.05 / -0.05). Floating-point delta — clamped to [0.05, 0.95]. |
| `resetmfact`, `reset_mfact`, `resetsplit`, `reset_split` | `[MONITOR]` | Reset the current workspace's master factor (split ratio) to its configured value. Restores the workspace rule's `mfact` for this workspace, else `default_mfact`. An optional output name targets that monitor instead of the focused one (what the shell's layout menu sends). |
| `togglegaps` |  | Toggle layout gaps on/off. |
| `incgaps` | `<DELTA>` | Resize gaps by `delta` pixels (positive widens, negative tightens). |

### Scroller

| Action | Arg | Description |
| --- | --- | --- |
| `set_proportion` | `<RATIO>` | Set the focused window's scroller width ratio (0.1 – 1.0). |
| `switch_proportion_preset` |  | Cycle through `scroller_proportion_preset` values. |

### Window

| Action | Arg | Description |
| --- | --- | --- |
| `togglefloating` |  | Toggle the focused window between tiled and floating. |
| `togglegroup`, `toggle_group`, `togglegroupmerge` |  | Group/ungroup the focused window with its layout neighbour (tabbed group). Hyprland-style window groups. Grouping collapses the windows into ONE tile that shows one member at a time, with a tab strip across the top (`group_bar_height`). If the focused window is already grouped, this pulls it back out; the group dissolves when only one member remains. No-op while `lockgroups` is on. Bind: `bind = super,g,togglegroup`. |
| `changegroupactive`, `change_group_active`, `groupcycle` | <code>&lt;next&#124;prev&gt;</code> | Cycle which member of the focused window's group is displayed. Wraps at the ends; moves keyboard focus to the newly-shown member. No-op if the focused window isn't grouped. Defaults to `next` when no arg. Binds: `bind = super,Tab,changegroupactive,next` / `bind = super+shift,Tab,changegroupactive,prev`. |
| `movegroupwindow`, `move_group_window`, `movewindowingroup` | <code>&lt;next&#124;prev&gt;</code> | Reorder the focused window within its group's tab strip (no wrap). Swaps the focused member with the adjacent one in tab order. No-op at the ends or if the focused window isn't grouped. |
| `movewindowtogroup`, `move_window_to_group` |  | Absorb the focused window into its layout neighbour's group. Like `togglegroup` but only ever ADDS to a group — never ungroups. Useful for 'pull the next window into my tabs'. |
| `lockgroups`, `lock_groups` | <code>&lt;on&#124;off&#124;toggle&gt;</code> | Freeze group/ungroup operations (existing groups still cycle). Hyprland `lockgroups`. While locked, `togglegroup` / `movewindowtogroup` / auto-group windowrules are no-ops, so you can rearrange windows without accidentally merging them. Defaults to `toggle`. Bind: `bind = super+alt,g,lockgroups,toggle`. |
| `togglefullscreen` | <code>[on&#124;off&#124;toggle]</code> | Toggle work-area fullscreen (bar stays visible). Window resizes to the monitor's work_area — i.e. everything below the bar / above an overlay. Layer-shell surfaces (noctalia bar, notifications) keep rendering on top. Standard `F11` feel. `on` / `off` set the state instead of flipping it. |
| `togglefullscreen_exclusive`, `togglefullscreen-exclusive`, `togglefullscreenexclusive` | <code>[on&#124;off&#124;toggle]</code> | Toggle exclusive fullscreen (bar hidden, full panel). Window covers the entire output (`monitor_area`) and the render path suppresses every layer-shell surface for that monitor — the bar literally disappears while exclusive fullscreen is active. Right behaviour for mpv / browser fullscreen movie / fullscreen games. `on` / `off` set the state instead of flipping it. |
| `raise_window` |  | Raise the focused window above the other windows on its current workspace. Changes scene stacking only; the window keeps its existing workspace membership and is not made sticky. |
| `snap_window`, `snapwindow` | `<POSITION>` | Float and snap the focused window to a numpad position on its monitor. Positions `7`/`8`/`9` map to top-left/top/top-right, `4`/`5`/`6` to left/center/right, and `1`/`2`/`3` to bottom-left/bottom/bottom-right. Edge positions fill half the work area; corners fill a quarter. Center keeps the current floating size. |
| `sticky_window`, `togglesticky`, `toggle_sticky`, `sticky` |  | Make the focused window visible on every workspace of its monitor. Keeps the window's single workspace assignment unchanged while showing it across every workspace of its current monitor. A second press restores ordinary workspace visibility. Equivalent to niri-float-sticky's per-window sticky, built into the compositor — no external daemon needed. Skipped silently for windows currently in scratchpad state. |
| `killclient` |  | Close the focused window (xdg `close` / X11 `WM_DELETE_WINDOW`). |
| `smartkillclient` |  | Compatibility action; close the focused window like `killclient`. Exclusive workspaces leave no multi-workspace membership to trim. |
| `movewin` | `<DX> <DY>` | Move the focused window by `dx` × `dy` pixels. Forces the window to floating. Bind multiple binds to step around (e.g. super+ctrl+h/j/k/l, ±40 px). |
| `resizewin` | `<DW> <DH>` | Resize the focused window by `dw` × `dh` pixels. Forces the window to floating; min size 50 × 50. |
| `moveresize` | <code>&lt;curmove&#124;curresize&gt;</code> | Start an interactive pointer grab to move (`curmove`) or resize (`curresize`). Intended for `mousebind` lines. Example: `mousebind = super,lmb,moveresize,curmove`. |
| `tagmon` | `<DIRECTION>` | Move the focused window to an adjacent monitor. |
| `disable_output`, `disable-output` | `<NAME>` | Soft-disable an output (migrates clients off it). Marks the named output (e.g. eDP-1) as disabled — clients on it are migrated to the first remaining enabled output, arrange + render skip it from then on. The smithay Output stays alive so a later `enable_output` resumes without a hotplug. The DRM panel itself is NOT powered down here (follow-up). Refused if it would leave zero active outputs. |
| `enable_output`, `enable-output` | `<NAME>` | Re-enable a previously soft-disabled output. Reverse of `disable_output`. Existing clients aren't automatically pulled back; they stay on whichever output the disable pass migrated them to. |
| `toggle_output`, `toggle-output` | `<NAME>` | Toggle disable/enable on an output by name. Convenience for dock/undock keybinds: `bind = super+ctrl,F12,toggle_output,eDP-1`. |
| `mirror_output`, `mirror-output`, `mirror` | `[SOURCE] [TARGET]` | Mirror one output onto another (presentation mode). Shows SOURCE's picture on TARGET, scaled to fit and letterboxed; TARGET leaves the layout (its windows move, the pointer can't enter it) until `stop_mirror` or either output unplugs. No args: the laptop panel onto the first external output. `mctl mirror eDP-1 DP-3`. |
| `toggle_mirror`, `toggle-mirror` | `[SOURCE] [TARGET]` | Stop mirroring, or start it like `mirror_output`. `bind = super,p,toggle_mirror`. |
| `stop_mirror`, `stop-mirror`, `unmirror` |  | Stop output mirroring; the target returns to the layout. No-op when nothing is mirrored. |

### Scratchpad

| Action | Arg | Description |
| --- | --- | --- |
| `toggle_named_scratchpad`, `togglenamedscratchpad`, `toggle-named-scratchpad` | <code>&lt;APPID&gt; &lt;TITLE&#124;none&gt; &lt;SPAWN&gt;</code> | Show / hide a named scratchpad (mango pattern); spawn if absent. First press launches the spawn-cmd if no client matches the appid+title regex; subsequent presses toggle hide/show. Works with windowrule `isnamedscratchpad:1`. |
| `togglescratchpadid`, `toggle_scratchpad_id` | `<ID>` | Show / hide one scratchpad window by its stable id (arg 1). What the shell's scratchpad chips send. Only acts on a window that is already a scratchpad; honours `single_scratchpad`. |
| `minimize`, `minimize_window`, `minimizewindow` | `[ID]` | Minimize the focused window, or the window with stable id ID. The window leaves its workspace until restored (`restore_last`, `restore_all`, `restore_window`, a click in the Scratchpads pill or a dock, or any activation). A shown scratchpad is tucked away instead. Apps' own minimize buttons and taskbars (wlr-foreign-toplevel) do the same. |
| `restore_last`, `restorelast`, `restore-last`, `unminimize` |  | Restore the most recently minimized window. Onto the focused monitor's current workspace, or back to its own workspace with `minimize_restore_in_place = 1`. No-op when nothing is minimized. |
| `restore_all`, `restoreall`, `restore-all` |  | Restore every minimized window. Oldest first, so the most recently minimized one ends up focused. |
| `restore_window`, `restorewindow`, `restore-window` | `<ID>` | Restore one minimized window by its stable id (arg 1). What the shell's Scratchpads pill sends. No-op unless that window is minimized. |
| `summon`, `taghere`, `tag_here`, `tag-here`, `bring_here`, `bringhere` | <code>&lt;APPID&gt; &lt;TITLE&#124;none&gt; &lt;SPAWN&gt; [OP]</code> | Bring an app to the current workspace, or launch it if not running. mango-here equivalent. Searches every monitor/workspace for a window matching the appid (and optional title) regex. If found, moves it to the focused monitor's active workspace and focuses it. If not, spawns the SPAWN command. When several windows match, repeated presses cycle through them (run-or-raise style). The optional 4th field OP combines appid+title: `and` (default), `or`, or `difference` (appid but not title). Hidden scratchpads are skipped — use `toggle_named_scratchpad` for those. Bind: `bind = alt,1,summon,^firefox$,none,firefox`. |
| `focusapp`, `raiseapp`, `runorraise`, `run_or_raise`, `focus_app` | <code>&lt;APPID&gt; &lt;TITLE&#124;none&gt; &lt;SPAWN&gt; [OP]</code> | Focus an app where it is (switch to its workspace), or launch it. Run-or-raise: the counterpart to `summon`. Instead of bringing the window to the current workspace, it goes TO the window — switches to the window's workspace/monitor and focuses it. Same matching as `summon` (appid/title regex, cycling on repeat, optional OP operator); spawns SPAWN if no instance is running. Bind: `bind = super,b,focusapp,^firefox$,none,firefox`. |
| `toggle_scratchpad`, `togglescratchpad` |  | Toggle every anonymous scratchpad on the focused monitor. |
| `unscratchpad`, `unscratchpad_focused`, `exit_scratchpad` |  | Reset the focused window's scratchpad / floating / fullscreen state. Emergency recovery — clears in_scratchpad, scratchpad_show, named_scratchpad, minimized, floating, fullscreen, maximized_screen so the next arrange treats it as a normal tile. |

### Overview

| Action | Arg | Description |
| --- | --- | --- |
| `toggle_overview` |  | Enter / leave the zoom-out overview of workspace windows. Geometric Grid arrangement of visible clients from the active workspace inside the zoomed work area (`overview_zoom`, default 0.5). Each window keeps a deterministic spot — Mango/Hypr-style spatial continuity. Trigger via keybind, hot corner (`hot_corner_top_left = toggle_overview`), or 4-finger touchpad swipe up (`gesture = swipe, 4, up, toggle_overview`). Pair with `overview_focus_next/_prev` for niri-style alt+Tab keyboard MRU cycling. |
| `togglejump`, `toggle_jump` | `[1]` | Open the overview with a jump hint on each window, or close it. Press a window's character to focus it and leave the overview; Escape leaves without a choice. `1` gives hints only to the windows on each monitor's current workspace. Hints come from `jump_labels` (mango's jump mode). |
| `overview_focus_next` |  | alt+Tab next thumbnail (opens overview if closed). Cycles forward through visible thumbnails. If overview is closed, opens it first and lands on the first thumbnail. Each step calls `focus_surface` so the border + smithay keyboard focus track the selection — overview stays open until `overview_activate` (or close keybind) commits the choice. |
| `overview_focus_prev` |  | alt+shift+Tab previous thumbnail (opens overview if closed). Reverse direction of `overview_focus_next`. Same auto-open behaviour and same focus-follows-cycle semantics. |
| `overview_activate` |  | Close overview keeping the currently-selected thumbnail focused. Bind to Enter (or Esc) to commit the keyboard-cycle's selection. Without a hover/focus target, falls through to `close_overview(None)` and restores the pre-overview workspace. |
| `toggle_grid_overview` |  | Enter / leave the grid overview specifically (ignores `overview_style`). `toggle_overview` picks grid or scroller per the config; this always drives the grid one. The `grid_overview_*` navigation verbs pair with it. |
| `open_grid_overview` |  | Open the grid overview (no-op if already open). |
| `close_grid_overview` |  | Close the grid overview (no-op if already closed). |
| `grid_overview_focus_next` |  | Grid overview: cycle to the next thumbnail. Grid-only counterpart of `overview_focus_next`. |
| `grid_overview_focus_prev` |  | Grid overview: cycle to the previous thumbnail. Grid-only counterpart of `overview_focus_prev`. |
| `grid_overview_activate` |  | Grid overview: commit the selected thumbnail and close. Grid-only counterpart of `overview_activate`. |
| `toggle_scroller_overview` |  | Enter / leave the niri-style scroller overview. Separate surface from the grid overview. `open_scroller_overview` / `close_scroller_overview` are the one-shot halves for press-to-open / Esc-to-close binds. |
| `open_scroller_overview` |  | Open the scroller overview (no-op if already open). |
| `close_scroller_overview` |  | Close the scroller overview (no-op if already closed). |
| `scroller_overview_focus_next` |  | Scroller overview: select the next column. |
| `scroller_overview_focus_prev` |  | Scroller overview: select the previous column. |
| `scroller_overview_activate` |  | Scroller overview: commit the selected column and close. |

### System

| Action | Arg | Description |
| --- | --- | --- |
| `spawn` | `<COMMAND>` | Run a shell command (passes through `sh -c`). |
| `sendkey` | `<COMBO>[,<APPID-REGEX>][,<FALLBACK>]` | Inject a synthetic key combo into the focused window. COMBO is `+`-joined modifiers + one key (xkb names): `ctrl+Tab`, `ctrl+shift+Tab`, `ctrl+Page_Up`. With an optional anchored APPID-REGEX the combo is sent only when the focused window's app_id matches; otherwise the optional FALLBACK action (`action[:arg]`, e.g. `focusdir:up`) runs. Handy on a touchpad gesture for browser tab switching. Layout-independent keys only (Tab, Page_Up/Down, arrows, F-keys, Home/End, Esc, Return, Space, digits). |
| `run_script`, `run-script`, `rhai-eval` | `<PATH>` | Evaluate a Rhai script against the live compositor (W3.2). Same binding surface + sandbox as ~/.config/mandir/init.rhai; works whether or not init.rhai exists. Hooks registered inside the script persist after the run. User-facing wrapper: `mctl run <file>`. |
| `dpms` | <code>&lt;on&#124;off&#124;toggle&gt; [OUTPUT]</code> | Real panel power off / on via DPMS. Arg 1 defaults to `toggle`; arg 2 is an optional connector name (`eDP-1`), otherwise all outputs. Any input afterwards wakes the screen, so an off is always recoverable. `mctl dispatch dpms off eDP-1`. |
| `force_send_frame_callbacks`, `force-send-frame-callbacks` |  | Send every window and layer surface a frame callback now. For an app that seems frozen because it waits for a frame callback (niri's action of the same name): a quick way to tell a compositor stall from an app bug. `mctl dispatch force_send_frame_callbacks`. |
| `loglevel`, `log_level` | `<LEVEL>` | Set the file-log level live (error / warn / info / debug / trace). Wrapper: `mctl log level <lvl>`. Defaults to `info`. |
| `logenabled`, `log_enabled` | `<BOOL>` | Turn file logging on / off live. Accepts 1/true/on/yes/enable(d) or their negatives. Wrapper: `mctl log enable` / `mctl log disable`. |
| `global_shortcuts_bind` | `<SPEC>` | Register an xdg-desktop-portal GlobalShortcuts binding. Sent by mandir-portal over the control socket — not meant for a `bind =` line. |
| `global_shortcuts_unbind` | `<SPEC>` | Drop an xdg-desktop-portal GlobalShortcuts binding. Portal-internal, like `global_shortcuts_bind`. |
| `screenshot`, `screenshot-screen`, `screenshot_screen` | `[window]` | Capture the focused output → optional swappy editor → file. Spawns `mscreenshot screen` (or `window` when arg is `window`). Saves under $SCREENSHOT_SAVE_DIR or $XDG_PICTURES_DIR/Screenshots as screenshot_TIMESTAMP.png. If swappy is installed, the capture opens for quick edits before it is saved. |
| `screenshot-window`, `screenshot_window` |  | Capture the focused window → editor → file. Spawns `mscreenshot window`. |
| `screenshot-region`, `screenshot_region` |  | Drag a region → editor → file. Spawns `mscreenshot area`. Uses `slurp` for selection. |
| `screenshot-output`, `screenshot_output` |  | Alias of `screenshot` — capture the focused output. Spawns `mscreenshot screen`. The `[NAME]` arg from earlier revisions is no longer honoured; the helper captures whatever is focused. |
| `screenshot-ocr`, `screenshot_ocr` | `[LANGS]` | Drag a region → OCR (tesseract) → copy the text. Spawns `mscreenshot ocr`. Optional arg = tesseract languages joined with `+` (e.g. `eng+tur`); default is $MSCREENSHOT_OCR_LANG, else eng+tur narrowed to the installed tesseract-data-* packs. |
| `screenshot-qr`, `screenshot_qr` |  | Drag a region → decode QR codes / barcodes → copy. Spawns `mscreenshot qr` (needs `zbarimg`, package zbar). A single http(s) link gets an "Open link" notification button; other payloads are only copied. |
| `screenshot-palette`, `screenshot_palette` |  | Drag a region → extract its dominant colours → copy. Spawns `mscreenshot palette`: 8 colours by median cut, copied as hex codes (one per line) with a swatch strip in the notification. |
| `reload`, `reload_config` | `[force]` | Reload `~/.config/mandir/config.conf`. Re-reads keybinds, animation params, window rules, layer rules. Also invalidates the runtime theme baseline so `theme default` resets to the freshly-parsed values. A config with errors (`mctl check-config`) is refused and the running one kept; `force` applies it anyway (not saved as the last-good generation, banner stays up). A file that can't be read is always refused. |
| `theme`, `set_theme` | `<preset>` | Live-swap the visual theme preset (no config reload). Built-in presets: `default` (restore the values from config.conf), `minimal` (no shadows/blur, thin square borders), `gaudy` (chunky rounded borders, deep drop shadows). Borders, shadows, blur all re-render on the next frame. |
| `session_save`, `save_session` |  | Save per-monitor workspace/layout state and per-workspace app lists to disk. Writes a JSON snapshot to `$XDG_STATE_HOME/mandir/session.json` (defaults to `~/.local/state/mandir/session.json`). Captures global workspace selection and per-monitor workspace history/layout/mfact/nmaster, plus every open window's app id, output, workspace and launch command (`/proc/<pid>/cmdline`) — the app lists `session_restore_windows` restores. |
| `session_load`, `load_session` |  | Restore global workspace and per-monitor layout state from disk. Reads `$XDG_STATE_HOME/mandir/session.json` and re-applies it to whatever monitors are present today (matched by output name). Snapshot entries for monitors that aren't connected get skipped (logged, not an error). Triggers an arrange + repaint so the new state is visible on the next frame. With `session_restore_windows = 1` it also moves open windows back to their saved output and workspace and relaunches saved apps that aren't open (each window they open lands on its saved tag). Never closes windows. `session_restore_at_login = 1` runs this at startup. |
| `session_end` | <code>&lt;reboot&#124;poweroff&#124;logout&#124;cancel&gt;</code> | Close every window gracefully, then reboot / power off / log out. Windows get a normal close request so browsers exit cleanly. Windows still open after `session_end_grace_ms` get a notification with a Cancel button; the action runs after `session_end_countdown_ms` or as soon as they close. `cancel` aborts a pending one. |
| `quit` |  | Exit the compositor cleanly. |
| `setkeymode` | `<MODE>` | Switch keymode (per-mode bind sets, like vim's modes). |
| `cyclekblayout`, `cycle_kb_layout`, `cycle-kb-layout` |  | Cycle the keyboard to the next configured xkb layout. No-op when a single `xkb_rules_layout` is configured. Wraps at the end of the list. The active layout name is published in the state snapshot (`keyboard_layout`) for the shell's keyboard-layout pill. |
| `internal_keyboard`, `internalkeyboard`, `toggle_internal_keyboard` | <code>[on&#124;off&#124;toggle]</code> | Turn the built-in keyboard off / on (default: toggle). For typing on an external keyboard over a laptop's own. The device is `internal_keyboard = <name>` (default: the i8042 keyboard). Turning it off is refused while it is the only keyboard, and unplugging the last other keyboard turns it back on. `internal_keyboard_auto = 1` turns it off when an external keyboard is plugged in. TTY consoles are not affected. |
| `toggle_touchpad`, `toggletouchpad`, `touchpad` | <code>[on&#124;off&#124;toggle]</code> | Turn the touchpad off / on (default: toggle). Every touchpad, until the next toggle or a reload that changes `disable_trackpad` (the configured state). Bind it to `XF86TouchpadToggle` with `bindl` so it also works on the lock screen (niri `toggle-touchpad`). |
| `force_unlock`, `force-unlock` |  | Restart a crashed lock screen (never unlocks). With the session locked and the locker gone, starts `mlock` again; the session stays locked until the password is typed. Ignored while a locker lives and while unlocked. mandir also restarts a dead locker on its own. The only unlock without the locker is `loginctl unlock-session` from a TTY or ssh. Not bound by default. |
| `chvt` | `<vt>` | Switch to virtual terminal &lt;vt> (default bind: Ctrl+Alt+F1…F12). Bound automatically on every config; the session pauses and resumes through logind/seatd. Ignored when mandir runs nested (winit). |
| `debug_dump`, `debug-dump`, `diagnose` |  | Dump compositor state (clients, monitors, layouts) to the log. |
| `wallpaper_set` | <code>&lt;*&#124;OUTPUT[,…]&gt; [fit=…] [bg=#rrggbb[aa]&#124;none] [fade=MS] [owner=TAG] &lt;PATH&gt;</code> | Draw an image as the compositor wallpaper on some or every output. Replaces the configured `wallpaper` there until `wallpaper_clear`. PATH is absolute: a headed `.raw` is read before the reply, other images decode in the background. fit is cover\|contain\|fill\|center\|scale-down; bg paints around a contained image; fade crossfades from the previous image. `get wallpaper` shows what is set. |
| `wallpaper_update` | <code>&lt;*&#124;OUTPUT[,…]&gt; [fit=…] [bg=#rrggbb[aa]&#124;none]</code> | Change the fit or background of a runtime wallpaper. Fails when nothing was set there with `wallpaper_set`. |
| `wallpaper_clear` | <code>[*&#124;OUTPUT[,…]] [owner=TAG]</code> | Drop runtime wallpapers; the configured `wallpaper` shows again. No argument or `*` clears every entry; owner= only those set with that owner. |

<!-- END dispatch-actions -->

## Keybindings

```
bind = MODIFIERS, KEY, ACTION[, ARG[, ARG…]]
```

- **Modifiers:** `super`, `ctrl`, `alt`, `shift`, or compound (`super+ctrl`);
  `NONE` for unmodified keys.
- **Key:** keysym name (`q`, `Return`, `Print`, `XF86AudioPlay`).
- **Action:** any entry from the catalogue above.

```ini
bind = super,       Return, spawn, kitty
bind = super,       q,      killclient
bind = super,       space,  togglefloating
bind = super,       1,      view, 1
bind = super+shift, 1,      tag,  1
bind = super+ctrl,  r,      reload_config

mousebind = super, btn_left,  moveresize, curmove
mousebind = super, btn_right, moveresize, curresize
```

`mctl check-config` flags shadowed/duplicate binds offline.

## Window rules

Match by `appid` regex, `title` regex, or both (`exclude_appid` /
`exclude_title` negate). Regexes are anchored `^…$` by convention; prefix
`(?i)` for case-insensitive.

```ini
windowrule = isfloating:1, appid:^pavucontrol$
windowrule = isfloating:1, width:800, height:560, appid:^org\.keepassxc\.KeePassXC$
windowrule = tags:1,   appid:^firefox$
windowrule = block_out_from_screencast:1, appid:^(KeePassXC|1Password)$
windowrule = isnamedscratchpad:1, appid:^kitty-scratch$
```

Debug without running mandir:

```bash
mctl rules --appid firefox --title "" --verbose   # Match / Reject(reason) per rule
```

## Tag rules

```ini
tagrule = id:1, layout_name:scroller, monitor_name:DP-3   # layout + home monitor
tagrule = id:9, layout_name:monocle
tagrule = id:5, wallpaper:/home/kenan/wall/lake.jpg       # per-tag wallpaper hint
```

`monitor_name:` pins the tag to an output — `view N` warps focus there, and
windowrules targeting `tags:N` inherit that monitor.

## Layer rules

Match the layer-shell `namespace` (regex) — bars, OSDs, launchers.

```ini
layerrule = noanim:1, layer_name:^waybar$
layerrule = animation_type_open:slide_left, animation_type_close:slide_left, layer_name:^rofi$
```

## See also

- **Full annotated reference:** <https://sanatana-linux.github.io/mandir/config-reference/>
- **Configuration walkthrough (site):** <https://sanatana-linux.github.io/mandir/configuration/>
- **Companion tools (`mctl`/`mlayout`/`mscreenshot`/`mlogind`/`mpower`):**
  <https://sanatana-linux.github.io/mandir/companion-tools/>
- **Scripting (`init.rhai`):** <https://sanatana-linux.github.io/mandir/scripting/>
