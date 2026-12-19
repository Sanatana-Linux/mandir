# Architecture — mandir

> Captured by /hub-setup full setup (Phase 6), 2026-12-19T03:47:25+00:00. Re-run to update.

## Module Structure

| Module / crate | Responsibility | Depends on |
|---|---|---|
| `mandir` | Wayland compositor: `MandirState` (`mandir/src/state.rs` + `state/*.rs`), udev/winit backends, hand-rolled protocols, custom GLES render elements (borders/shadows/blur/rounded), tiling integration, IPC server | `mandir-config`, `mandir-layouts`, `mctl` protocol types, Smithay, calloop, wayland-server |
| `mandir-config` | `.conf` parser, diagnostics, validator, action catalogue, stock settings/binds defaults (`stock-settings.conf`, `stock-binds.conf`), generations | serde parser, `mandir-layouts` |
| `mandir-layouts` | Pure tiling layout algorithms (tile, scroller, grid, monocle, …) with snapshot tests | none (pure) |
| `mctl` | Compositor IPC client + dispatch/action catalogue + `check-config`; generated action docs/completions | `mandir-config`, `mshell-ipc` |
| `mshell` | GTK4 + Relm4 desktop shell binary: bars, menus, settings, dashboards, notifications, OSD, plugins | `mshell-crates/*` |
| `mshell-crates/*` | ~35 helper crates: `mshell-frame` (bar strips/menus/widgets), `mshell-core` (app/IPC), `mshell-config` (schema + defaults), `mshell-style` (SCSS + matugen), `mshell-services`, `mshell-mandir-client`, `mshell-plugin-*`, etc. | GTK4 0.11, Relm4 0.11, gtk4-layer-shell 0.8, zbus 5, wasmtime 36 |
| `mplugin-sdk` | Standalone (excluded) wasm32-wasip2 plugin SDK and WIT world shared with `mshell-plugin-host` | wit-bindgen |
| `mlogind`, `mgreet`, `mlock`, `mpower`, `mpicker`, `mwizard`, `mvpn`, `start-mandir`, `mandir-portal`, `mscreenshot`, `mandir-fs`, `mandir-logging`, `mcal`, `mdots`, `mlayout`, `mvisual`, `mtm` | Session/login, greeter, lock screen, power, pickers, wizard, VPN, session launcher, portal, screenshot, filesystem helpers, logging, calendar, dots, monitor layouts, visual tooling, time tracking | shared crates + system libs (PAM/polkit/drm) |
| `scripts/` | CI gates and smoke tests (build groups, design lint, panic ratchet, file-size, docs drift, wasm fixtures, install checks) | bash, python3 |
| `nix/` | Flake package + NixOS/Home-Manager modules | nixpkgs, flake-parts |
| `docs/` | mkdocs Material documentation site and design notes | mkdocs, python-markdown |
| `contrib/` | Shell completions, example init.rhai, plugins, session helpers | mandir/mctl CLI definitions |

## Design Patterns

- **Layer-surface frame split**: the frame shape is split across top/bottom bar strips, left/right border strips, and a menu overlay (`mshell-frame/src/frame/{strips,pieces}.rs`) so buffers are tiny when menus are idle.
- **Exclusive-zone spacer**: a separate `frame_spacer` layer surface owns the work-area reserve (`BarOutput::ReserveHeight { reserve, band, full }`); a revealed bar reserves its full height, an auto-hidden bar floats and reserves zero.
- **Hidden strip collapse**: hidden bar strips shrink to a 1px edge hover box; this avoids GTK window min-size leftovers and avoids the compositor's layer blur (`blur_layer = 1`) painting a blurred band under a full-height transparent surface.
- **Layered defaults**: `mandir-config/src/stock-settings.conf` / `stock-binds.conf` are compiled defaults; `mandir/assets/default-*.conf` are fully commented mirrors merged under user config.
- **Pure decision helpers**: parser/state-machine decisions live in plain structs/functions tested without GTK/sockets; GTK wiring stays thin.
- **Build groups**: workspace members are split into `compositor` and `shell` groups in `scripts/build-groups.sh` so feature unification cannot change zbus behavior across the two stacks.
- **WASM component plugins**: wasmtime 36 + wasmtime-wasi + WIT world; host and guest fixtures under `mshell-plugin-host/tests/fixtures/`.
- **Generated docs/completions**: action catalogue drives `mctl` docs, man pages and completions; drift-checked in CI.

## Layering

Compositor core (`mandir`) owns Wayland/DRM/input and tiling state; `mandir-config`/`mandir-layouts` are pure libraries below it; `mctl` talks to the compositor over IPC; `mshell` (GTK4) consumes compositor state via `mshell-mandir-client` and renders bars/menus on layer-shell surfaces; `mshell-frame` sits above `mshell-config`/`mshell-style`/services. System integration (PAM/polkit/portal/logind) sits behind `mlogind`/`mshell-privileged`/`mandir-portal`.

## Data Flow

1. `start-mandir` -> `mandir` compositor starts from `~/.config/mandir/config.conf`, validates config, opens DRM/udev outputs, and starts IPC socket.
2. `mshell` connects via `mshell-mandir-client`, reads `~/.config/mandir/mshell/*.yaml` profile + config, and creates layer-shell bars/spacers per monitor.
3. Bar visibility state changes flow through `BarInput`/`BarOutput` -> `FrameInput::SpacerReserve` -> `EdgeStrips::set_band` and `FrameSpacer`, updating the painted band and exclusive zone together.
4. Config edits arrive through config effects; parser merges compiled defaults with user file and writes generation snapshots. `mctl` dispatch commands flow over IPC to `MandirState` handlers; `mshellctl` uses D-Bus to `mshell-core`.
5. Plugin/OSD/notification flows use `wayle-*` services on zbus/PipeWire/NetworkManager/UPower, rendered by mshell widgets.

## Key Abstractions

| Name | Type | Path | Purpose |
|---|---|---|---|
| `MandirState` | struct | `mandir/src/state.rs` | Long-lived compositor state: clients, monitors, layouts, focus, grabs |
| `Frame` / `EdgeStrips` / `FrameDrawWidget` | relm4 components/widgets | `mshell-crates/mshell-frame/src/frame*` | Frame layer surfaces, strip sizing, input regions, frame painting |
| `BarModel` / `BarInput` / `BarOutput` | relm4 component + enums | `mshell-crates/mshell-frame/src/bars/bar.rs` | Bar reveal/hover/popup-hold state and `ReserveHeight { reserve, band, full }` |
| `BarWidget` | enum | `mshell-crates/mshell-config/src/schema/bar_widgets.rs` | Serializable bar-widget catalogue |
| `Config` / `ConfigStore` | struct/reactive store | `mandir-config`, `mshell-config` | Parsed/validated configuration and defaults |
| `WindowGroup` | struct | `mshell-crates/mshell-core/src/relm_app.rs` | Per-monitor frame + bar controller group |

## Coupling Analysis

- Tight coupling inside `mshell-frame` between bar state, strip sizing, and frame painting; changes to `ReserveHeight`/`set_band` must keep both painted band and spacer expectation aligned.
- Config schema changes ripple `mandir-config` <-> `mshell-config` <-> example profiles/fixtures <-> docs; re-bless goldens and run both crates' tests.
- Cross-stack coupling is through IPC types (`mshell-mandir-client`/`mctl`), not direct crate dependency; feature unification across groups is guarded by build groups.
- No circular crate dependencies flagged by build groups; `mandir-layouts` and pure parser helpers are intentionally leaf modules for testability.
