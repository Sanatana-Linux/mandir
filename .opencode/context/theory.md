# Project Theory — mandir

> Captured by /hub-setup full setup (Phase 6), 2026-12-19T03:47:25+00:00.
> Living documentation of how this system works.

## Domain Language

| Term | Definition |
|---|---|
| mandir | The Wayland tiling compositor binary/session (`~/.config/mandir/config.conf`), layered on Smithay; tag-based workflow in dwm/dwl tradition |
| mshell | The GTK4/Relm4 desktop shell process providing bars, menus, dock, notifications, OSD, settings, control center |
| mctl | Compositor IPC client and dispatch/action catalogue (`mctl dispatch`, `mctl get layers/clients/state/monitors`) |
| mshellctl | Shell IPC control tool over D-Bus (bar, menu, dock, audio, notifications, session) |
| tag / tagset | Per-monitor workspace mask (up to 10 tags) with active tag mask/view; layouts and per-monitor state tracked per monitor |
| scratchpad | Named floating window (e.g. dropdown-terminal) toggled by bind; shown/hidden via scratchpad state with 70% size default |
| frame strip | One of the layer-shell surfaces (top/bottom bar strips, left/right border strips) painting the frame shape; separate from full-output overlay |
| frame spacer | Dedicated layer surface owning the work-area exclusive zone; visible/reserved only when a bar band is shown/revealed |
| band / reserve / full | For each bar: `band` = painted bar height (0 hidden), `reserve` = exclusive-zone height (only revealed bars), `full` = natural bar height (`ReserveHeight { reserve, band, full }`) |
| hidden bar strip | A collapsed 1px layer surface at the screen edge that keeps the hover target alive without reserving or painting a band |
| layerrule / windowrule | Config rule lines matching layer namespaces/app ids to set animation, shadow, blur, border, fullscreen etc. |
| island mode | Opt-in bar transparency style where widgets float as opaque pills inside a transparent bar (`islands`) |
| auto-polarity | Matugen derives Light/Dark from wallpaper average luminance and propagates to GTK apps |
| mdock | Standalone dock surface variant reusing `MandirDock` (`mdock_surface.rs`) |
| mlogind / mgreet | Replacement login daemon/greeter pair (session management via uwsm/wayland session) |
| mplugin | Wasm32-wasip2 component plugin loaded by `mshell-plugin-host` through WIT world |

## External Services / Integrations

| Integration | Mechanism |
|---|---|
| Wayland clients / layer-shell | `wayland-server`/`wayland-client` 0.31, protocols in `mandir/src/protocols`, gtk4-layer-shell 0.8 in shell |
| Audio/media | PipeWire/Pulse via `wayle-audio`, MPRIS/media via `mshell-services` |
| Network/Bluetooth/Battery/Power | NetworkManager, BlueZ, UPower, power-profiles via `wayle-*` crates on zbus 5 |
| Notifications | `wayle-notification` (vendored, rusqlite persistence transitive) |
| System auth/privilege | PAM (`mlogind`), polkit agent (`mshell-polkit`), `mshell-privileged` helper, Secret Service keyring 4 |
| Portal/screenshot/clipboard | `mandir-portal` backend, `grim`/`slurp`/`wl-copy` helpers |
| X11 | Xwayland via Smithay xwm |
| Config/theme tooling | `matugen` palette generation, `grass` SCSS compile, `rhai` embedded scripting |

## Environment Configuration

| Variable / path | Purpose |
|---|---|
| `~/.config/mandir/config.conf` + `conf.d/`, `binds.conf`, `binds.d/` | Compositor/settings config, binds, rule fragments |
| `~/.config/mandir/mshell/` (`profiles/*.yaml`) | Shell profiles and mshell user config |
| `~/.config/mandir/layouts/`, `calendars/`, `twilight/` | Monitor layouts, calendar data, legacy paths |
| `~/.cache/mandir/` (`mshell-colors.toml`, wallpaper cache), `~/.cache/mshell/` | Matugen palette, active profile, cache JSON |
| `XDG_RUNTIME_DIR` (`wayland-*`, mandir IPC socket) | Session/display sockets |
| `nix develop` env | GTK 4.20+ / Rust toolchain / clippy / rust-analyzer dev shell |
| CI env | `MANDIR_REQUIRE_WASM_FIXTURES=1`, `MANDIR_BLESS_DOCS=1`, `MSHELL_BLESS_GOLDEN=1` (test blessing) |
| `SMOKE_NO_NESTED`, `PANIC_RATCHET_BASE` | Smoke/gate script controls |

## Critical Paths

1. **Login/session**: `mlogind`/greeter -> `start-mandir` -> `mandir` compositor starts on DRM outputs -> `uwsm` starts `mshell.service` -> shell connects to compositor and builds per-monitor bars/frame strips.
2. **Bar visibility**: pointer enters 1px strip edge -> `BarInput::SetHovered(true)` -> revealer expands bar + `ReserveHeight` band (auto-hidden floats, reserve 0) -> leave schedules hide after `auto_hide_delay_ms`; popup hold keeps bar reserved open while a menu is open.
3. **Window management**: client maps -> `finalize_initial_map` assigns monitor/tags/layout -> `arrange_monitor` computes tiling geometry -> redraw borders/frames; smartgaps/gaps config drives geometry.
4. **Config**: parse `config.conf` + fragments -> validate/diagnose unknown keys -> apply via config store effects -> regenerate stock/mirror docs when defaults change; `mctl check-config` validates offline.
5. **IPC/control**: `mctl dispatch` -> compositor action handler; `mshellctl` -> zbus `mshell-core` command handler; bar/menu actions use relm4 messages.
6. **Plugins/wasm**: WIT contract -> host loads component from `mshell-plugin-host` -> CLI/menu widgets exposed by plugin.

## Entry Points

- `start-mandir` (`start-mandir/`): session launcher wrapper for compositor.
- `mandir/src/main.rs`: compositor startup, CLI/backend selection (`--winit` nested dev), signal handling.
- `mshell/src/main.rs`: GTK/Relm4 shell app startup.
- `mctl/src/bin/mctl/main.rs` and `mshellctl/src/main.rs`: IPC CLI clients.
- `mandir-portal`: XDG desktop portal backend.
- Flake: `flake.nix` + `nix/default.nix` package, `nixosModules.mandir` / `homeManagerModules.mandir`.

## Scheduled Jobs / Background Services

- Mshell internal pollers/timers (weather, battery, sysstat sensors, media, notification watchers, crash watcher inotify).
- GitHub Actions: `soak.yml` weekly proptest + nightly fuzz; `docs.yml` deploy on main; `cachix.yml` cache push.
- No database migrations or cron job in repo.

## Security Boundaries

- Privileged surface: `mshell-privileged` D-Bus helper + polkit policy (`org.mandir.mshell.privileged.policy`), PAM config under `mlogind/extra`, keyring via Secret Service.
- Compositor parses untrusted client protocol requests and config files; validator and fuzz targets (`fuzz/`) guard parser paths; panics are treated as bugs via panic ratchet.
- Unsafe FFI (DRM/PipeWire/PAM/clipboard) confined to explicit unsafe blocks; `unsafe_op_in_unsafe_fn = "deny"`.
- Xwayland and portal mediate X11/screencast flows; `mshell-privileged` runs under user session bus with polkit checks.
