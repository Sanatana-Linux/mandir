# Architecture Decisions — mandir

> Auto-extracted by /hub-setup full setup (Phase 6), 2026-12-19T03:47:25+00:00.
> These are decisions inferred from the codebase, not manually written ADRs.

## Decisions

- **Pattern: per-monitor frame + bar controllers** — `WindowGroup` in `mshell-crates/mshell-core/src/relm_app.rs` owns each output's frame and bars so tags/layouts/bars are per-monitor; "all bars" IPC verbs iterate every group.
- **Pattern: frame split across layer surfaces** — top/bottom strips own bar bands + edge overhang, left/right strips own border ring, overlay only realized while menus are open; rationale is GPU swapchain memory (full-output surface cost) and menu animation staying on one surface.
- **Pattern: FrameSpacer owns the exclusive zone** — strips never reserve work area; a separate spacer layer surface gets heights via `BarOutput::ReserveHeight { reserve, band, full }`. Auto-hidden bars float (reserve 0) and only revealed bars reserve height; rationale is avoiding window jumps on hover and single-jump resize instead of per-frame revealer height streaming.
- **Pattern: hidden strips collapse to 1px** — with `blur_layer = 1` the compositor blurs under any non-opaque layer surface; a full-height transparent strip painted a blurred wallpaper band over the screen edge. Collapsing to the 1px hover box (pin to edge via vexpanding filler, input region unions the edge row) avoids both the blur band and stale layer geometry.
- **Pattern: compiled stock config + commented mirrors** — `mandir-config/src/stock-settings.conf`/`stock-binds.conf` are embedded defaults; `mandir/assets/default-config.conf`/`default-binds.conf` are fully commented mirrors merged beneath user config so options remain discoverable without being active.
- **Pattern: pure decision helpers with thin GTK/IPC shells** — parser/state-machine logic lives in plain functions/structs tested via cargo test/insta; rationale is testability without a live Wayland/GTK display and regression protection (including GPU-math CPU reference implementations).
- **Pattern: build groups for workspace feature isolation** — `scripts/build-groups.sh` separates `compositor` and `shell`; rationale documented as zbus runtime feature unification causing startup panics when unified across stacks.
- **Pattern: wasm component plugins** — `wasmtime` 36 + WIT world shared by `mplugin-sdk` (edition 2021, wasm32-wasip2) and `mshell-plugin-host`; conflicts are prevented by `cmp` of both `world.wit` copies.
- **Layering: compositor core / pure config+layouts / shell UI** — `mandir` depends on `mandir-config`/`mandir-layouts`; mshell consumes compositor through IPC client crate rather than linking into compositor; rationale is decoupled restart/rebuild cycles (shell restart vs full compositor session) and GTK version isolation.
- **CI runtime: Arch container** — GTK shell crates require GTK >= 4.20 to link (`gtk4-rs` 0.11 `v4_20`), so CI runs in Arch; Ubuntu runners ship older GTK.
- **State/config storage: filesystem + serde** — no database; migrations are config generations and cache files; `rusqlite` only transitive through vendored notification persistence.
- **Persistence: default stock settings/binds must not change wallpaper** — builds/tests leave user `wallpaper_dir`/wallpaper untouched; wallpaper theme colors regenerate at runtime via matugen.
- **Tooling: panic ratchet + file-size gate + design lint** — compositor panic kills the desktop and shell panic kills the bar, so non-test unwrap/expect/panic counts may only go down and god files must split along seams; SCSS design lint enforces token usage.
