# mshell GTK + SCSS Rules — mandir

Project-specific rules for the GTK4/Relm4 shell (`mshell`, `mshell-crates/*`) and its stylesheet.

> Project-specific rules for mandir — GTK4 shell, SCSS, and config defaults

## GTK / Relm4 Shell

- `mshell` is a GTK4 desktop shell built with Relm4 and `gtk4-layer-shell` 0.8; its helper crates live under `mshell-crates/` (`mshell-frame` owns bars, menus, widgets; `mshell-config` owns schema/defaults; `mstyle` owns SCSS and runtime style management; `mshell-core` owns the app/IPC).
- The shell is one process for bars/menus/notifications/OSD. A panic or a blocking call on the GTK main thread stalls or kills the bar. Keep slow I/O and polling off the UI thread; the design lint (`scripts/design-lint.sh`, `mshell-frame/DESIGN.md §15`) enforces patterns that must not appear in `mshell-crates/`.
- `mshell-frame` functions should keep decisions in plain, unit-testable helpers and keep GTK wiring thin. Follow existing Relm4 component/message patterns in the file you are editing.
- Layer-shell bars are separate top/bottom strip layer surfaces (`mshell-crates/mshell-frame/src/frame/strips.rs`) plus a `frame_spacer` surface that owns the work-area exclusive zone. Auto-hidden bars float over windows and reserve zero space; only bars pinned/always-visible (`revealed`) reserve height (`BarOutput::ReserveHeight { reserve, band, full }`).
- Hidden bar strips collapse to a 1px edge hover box on purpose. With `blur_layer = 1`, the compositor blurs under every non-opaque layer surface; a full-height transparent strip would paint a blurred band over the wallpaper/windows. Do not restore the constant full-height strip surface.
- Each monitor has its own frame/bars/tags/layout. "All bars" verbs (`bar reveal-all/hide-all/toggle-all`) must iterate every window group's frame; don't resolve only the focused monitor.
- In every bar section (`left_widgets`, `center_widgets`, `right_widgets`), place a `Separator` between every pair of applets. Apply this to both bars and all shipped profiles; never leave two applets adjacent in the same section.
- GPU layer surfaces: changing opacity/visibility of a GTK window changes whether the compositor's layer blur applies. Verify pixel output, not just screenshot eyeballing.

## SCSS and Styling

- Stylesheet source is `mstyle/scss/**`; `mstyle/build.rs` watches the tree and compiles `main.scss` with `grass` into the binary at build time. `mstyle` owns GTK provider order, theme reload, and user CSS. Editing SCSS alone requires rebuilding `mshell` to see it.
- Match existing token variables (`--surface`, `--primary`, `--sg-*`, `--radius-*`) and component files under `01-tokens/`, `04-components/`, `05-surfaces/`, `06-windows/` rather than hardcoding colors.
- GTK CSS specificity beats source order across equal-priority providers: theme rules such as `.background` or `window.csd` can outrank a bare class. Use selectors scoped to the widget node (e.g. `window.frame-window`) and verify the actual rendered color.
- Buttons/dock icons should share the standard pill classes (`ok-button-surface`, `ok-bar-widget`, etc.). Do not swap a selected widget to `ok-button-primary` if the bar-pill override leaves dark `on-primary` ink; use a state wash like the rest of the bar.
- Window borders use `borderpx` (f32) and `border_radius` from `mandir-config/src/stock-settings.conf`; stock default radius matches the rounded bar buttons (11).

## Configuration Defaults and Stock Files

- Compiled defaults live in `mandir-config/src/stock-settings.conf` and `stock-binds.conf`. The shipped files `mandir/assets/default-config.conf` and `default-binds.conf` are fully commented mirrors (every line prefixed with `# `) used as fallback by the parser/validator.
- When changing a stock default: edit the `stock-*.conf`, regenerate the matching commented mirror, update any example profiles (`mshell/examples/profiles/*.yaml`) and golden fixtures (`MSHELL_BLESS_GOLDEN=1 cargo test -p mshell-config real_profile_round_trips_byte_stable`), then run `mandir-config` and `mshell-config` tests.
- Config parsing/validation code lives in `mandir-config/src/parser*`, `validator*`, `types.rs`; `mctl check-config --strict --config mandir/src/config.example.conf` is the CI gate. `mandir/src/config.example.conf` should stay valid.
- Bar widget variants live in `mshell-crates/mshell-config/src/schema/bar_widgets.rs` and `schema/config/bars.rs`; adding a widget requires matching the `BarWidget` enum arms, display names, default widgets, profiles, and fixtures.

## Shell IPC and Control

- Compositor IPC is `mctl` (`mctl get layers|clients|state|monitors`, `mctl dispatch <action>`); shell IPC is `mshellctl` (`mshellctl bar ...`, `menu`, `dock`, `session`, …). They talk to different daemons — don't confuse them.
- `mshellctl bar reveal-all` pins bars permanently (`SetRevealed(true)`) until `hide-all`; use it only for tests and always restore `hide-all` when done, or bars stay visible and reserve space.
- Do not change the user's wallpaper or write `wallpaper_dir` unless explicitly asked.
