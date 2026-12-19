# Coding Conventions — mandir

> Captured by /hub-setup full setup (Phase 6), 2026-12-19T03:47:25+00:00. Re-run to update.

## Naming

| Item | Convention |
|---|---|
| Rust types/traits | `PascalCase` (`MandirState`, `FrameDrawWidget`, `BarModel`) |
| Functions/vars/modules | `snake_case` (`apply_sizes`, `set_band`, `spacer_reserve`) |
| Constants/statics | `SCREAMING_SNAKE_CASE` (`GENERIC_APP_ICON`) |
| Crates | kebab-case directory/package names (`mshell-frame`, `mandir-config`) |
| Files | module names `snake_case.rs`; tests `<module>_tests.rs`; snapshots `*.snap` |
| SCSS | kebab-case classes/tokens (`ok-bar-widget`, `--surface-container`, `--radius-lg`) |
| Nix options | `programs.mandir.*`, module options enable-by-option pattern |

## File Organization

- Compositor subsystems live under `mandir/src/{state,backend,protocols,render,layout,input_handler,ipc}/`; state handlers split into `state/*.rs`, not one god file.
- Shell subsystems live in `mshell-crates/mshell-*` crates; `mshell-frame` splits frame, bars, menus, widgets, crashes, etc. into submodules. Respect `scripts/file-size-limits.txt`.
- Tests co-locate in `#[cfg(test)] mod tests` inline or sibling `<module>_tests.rs`; integration test dirs exist per crate (`mctl/tests`, `mlogind/tests`, …). Snapshots committed under `mandir/src/tests/snapshots` and inline insta.
- Assets/docs: `docs/` mkdocs pages, `man/` generated man pages, `contrib/completions/` generated completions, `mshell/examples/profiles/` profiles.

## Error Handling

- Use `Result` + crate error types; log/degrade instead of panicking. `panic-ratchet.sh` enforces non-test panic counts; baseline raises require `PANIC-BASELINE-RAISE: <reason>` trailer.
- Structured logging via `tracing` (`info!`, `warn!`, `error!`) in daemons/shell; avoid `println!`/`eprintln!` in shipped code paths.
- Compositor errors (config parse, IPC, protocol) are reported through diagnostics/error responses and degraded UI, not process aborts.
- `unsafe` is isolated in explicit unsafe blocks (`unsafe_op_in_unsafe_fn = "deny"`); `#[allow(clippy::...)]` needs a comment explaining why.

## Testing

- Framework: `cargo test --locked -p <crate>`, workspace `cargo test --workspace --locked`; snapshots via insta; property tests via proptest (soak workflow); fuzz targets in `fuzz/`.
- Unit tests inline or sibling `<module>_tests.rs` with `#[path = "<module>_tests.rs"]` then `#[cfg(test)] mod <module>_tests;`.
- Live/UI tests: debug build + `mctl`/`mshellctl`/`grim` pixel probes (see `mandir-live-verify` skill); never restart the user's compositor session unprompted.
- Generated artifacts: re-bless docs with `MANDIR_BLESS_DOCS=1 cargo test -q -p mctl --lib actions::tests::docs_embed_the_current_action_reference`, golden profiles with `MSHELL_BLESS_GOLDEN=1 cargo test -p mshell-config real_profile_round_trips_byte_stable`, completions with `./contrib/completions/generate.sh --check`.

## Imports

- Rust 2024 edition module imports; std first, external crates, crate modules; avoid wildcard imports except preludes (`relm4::gtk::prelude::*`, `super::*` in submodules).
- Crate boundaries respected: pure crates (`mandir-layouts`, config parser helpers) avoid GTK/Wayland dependencies.

## Code Style

- Formatter: `cargo fmt --all` (rustfmt defaults), `nix fmt` (alejandra). CI gate `cargo fmt --all -- --check`.
- Clippy: workspace `-D warnings` with documented crate-level allows in `mandir/src/main.rs` and `clippy.toml` interior-mutability allowlist.
- Comments/docstrings explain *why* and constraints/past bugs, not what; module docs carry architecture rationale.
- SCSS: edit `mshell-crates/mshell-style/scss/**`; use tokens/functions instead of hardcoded colors/raw spacing/radius/fonts/literal durations (`scripts/design-lint.sh`, DESIGN.md §15). Compiled by grass in `build.rs`; rebuild mshell to see changes.
- Config defaults: edit `mandir-config/src/stock-*.conf` then regenerate commented mirrors `mandir/assets/default-*.conf`.

## Git Conventions

- Conventional commits: `feat(scope): ...`, `fix(scope): ...`, `chore(scope): ...`, `docs(...)`; body explains why and rejected alternative in plain prose.
- One focused change per commit/PR; golden fixture/re-bless changes included with the feature.

## API Patterns

- No REST/GraphQL. IPC is Wayland protocols (compositor <-> clients), Unix-socket/CLI (`mctl`, `mshellctl` D-Bus via zbus 5), XDG desktop portal (`mandir-portal`), and WIT components for wasm plugins.
- `mctl dispatch <action>` action catalogue and `mshellctl` subcommands are the user-facing control API; generated completions/man pages must be regenerated after flag changes.
- Config files are line-oriented `key = value` with sections/comments; parser/validator key lists live in `mandir-config/src/parser/rules.rs` and `validator.rs`.

## Database Access

None. No first-party ORM/database; `rusqlite` exists only transitively through vendored `wayle-notification` persistence. State files (config generations, cache JSON/TOML, wallpaper cache) use filesystem + serde.
