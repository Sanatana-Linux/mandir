<!-- Generated: 2026-12-19 | Updated: 2026-12-19 -->

# mandir — Project Instructions

Wayland tiling compositor (Rust + Smithay) and the `mshell` GTK4 desktop shell, built and packaged through a Nix flake. A multi-crate Cargo workspace with CI running in an Arch container (GTK >= 4.20 for the shell crates).

## Technology Stack

- **Language:** Rust, edition 2024, `rust-version = 1.93` (`rust-toolchain.toml` pins the toolchain)
- **Compositor:** `mandir` — Smithay, udev + winit backends, custom GLES render elements (borders, shadows, blur, HDR scaffolding), hand-rolled Wayland protocols, Rhai scripting
- **Shell:** `mshell` — GTK4 + Relm4 + `gtk4-layer-shell` 0.8, style in SCSS compiled by `grass` in `mshell-style/build.rs`
- **Workspace tools:** `mctl` (IPC + action catalogue), `mshellctl`, `mlogind`, `mgreet`, `mlock`, `mpower`, `mpicker`, `mwizard`, `start-mandir`
- **Build/packaging:** Cargo workspace + Nix flake (`flake.nix`, `nix/`), `justfile`, `Cargo.lock` locked builds
- **Formatting/lint:** `cargo fmt --all`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `alejandra` for Nix, plus repo gates under `scripts/`
- **Docs:** mkdocs (`mkdocs.yml`, `docs/`), strict build in CI

## Key Directories

| Path | Purpose |
|------|---------|
| `mandir/` | Compositor binary; state, backends, protocols, render elements |
| `mandir-config/` | `.conf` parser + validator; `stock-settings.conf` / `stock-binds.conf` are compiled defaults |
| `mandir-layouts/` | Tiling layout algorithms (tile, scroller, grid, monocle, …) |
| `mctl/` | Compositor IPC client + dispatch/action catalogue |
| `mshell/` | GTK4 desktop shell (bar, menus, settings, dashboards) |
| `mshell-crates/` | ~40 shell helper crates (`mshell-frame`, `mshell-config`, `mshell-style`, …) |
| `scripts/` | Build-group, design-lint, panic-ratchet, file-size, docs-drift, smoke gates |
| `docs/` | mkdocs site and design notes |
| `nix/` | Flake package/module definitions |

## Build, Test, Format

Commands below run inside the dev shell when needed: `nix develop --command <cmd>`.

| Task | Command |
|------|---------|
| Build one crate | `cargo build --locked -p mandir` / `-p mshell` |
| Build workspace | `cargo build --workspace --locked` |
| Test one crate | `cargo test --locked -p <crate>` |
| Workspace tests | `cargo test --workspace --locked` |
| Format | `cargo fmt --all` |
| Clippy gate | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| Feature-group check | `./scripts/build-groups.sh each cargo check --locked` |
| Config validation | `cargo run --locked -q -p mctl -- check-config --strict --config mandir/src/config.example.conf` |
| Nested compositor | `cargo run --bin mandir -- --winit` |
| Full CI mirror | `just check` (slow; build groups, lint gates, tests) |
| Nix format/check | `nix fmt` (alejandra), `nix flake check` |

## Conventions and Gotchas

- Match the repo's dense why-not-what docstrings; comments explain constraints and past bugs, not what the code does. Conventional commits (`feat(render): ...`, `fix(mshell): ...`), bodies explain *why* and the alternative.
- Build groups: a crate that only compiles because the workspace-wide feature union enables something for it will fail `./scripts/build-groups.sh`. Check individual features explicitly.
- Panic ratchet: new `.unwrap()` / `.expect(` / `panic!(` in non-test code fail CI unless the baseline is ratcheted (requires a `PANIC-BASELINE-RAISE: <reason>` commit trailer) — prefer Result + log/degrade.
- File-size gate: god files listed in `scripts/file-size-limits.txt` have max lines; put new code in the submodule that owns it rather than raising a limit (`FILE-SIZE-RAISE:` trailer needed to raise).
- `unsafe_op_in_unsafe_fn = "deny"` in the workspace lints: every unsafe op sits in an explicit `unsafe {}` block even inside `unsafe fn`. Don't add `#[allow(clippy::...)]` without a comment explaining why.
- Test helpers belong in sibling `<module>_tests.rs` declared as `#[path = "<module>_tests.rs"] #[cfg(test)] mod <module>_tests;` (that exact order so `scripts/panic-ratchet.sh` recognises test code).
- Shell style: edit `mshell-style/scss/**`; the stylesheet is compiled by `build.rs` at build time. Stock settings/binds: edit `mandir-config/src/stock-*.conf`, then regenerate the commented mirrors in `mandir/assets/default-*.conf` — never hand-edit only the generated copy.
- Action docs, completions and man pages are generated and checked for drift: re-bless with `MANDIR_BLESS_DOCS=1 cargo test -q -p mctl --lib actions::tests::docs_embed_the_current_action_reference` and `./contrib/completions/generate.sh --check`.
- Golden profile fixtures: re-bless with `MSHELL_BLESS_GOLDEN=1 cargo test -p mshell-config real_profile_round_trips_byte_stable`; run the full `mshell-config` tests afterwards.
- Live UI changes (bars, borders, dock, layer blur) need runtime verification: use the `mandir-live-verify` skill. Never restart/log out of the user's compositor session without explicit confirmation.
- When deployed as an `/etc/nixos` submodule: commit+push mandir first, bump the submodule and `flake.lock` in `/etc/nixos` (`nix flake lock --update-input mandir`), commit there, then run `nixos-rebuild switch --flake /etc/nixos#bagalamukhi --impure --sudo` and let it finish. A switch restarts mshell and may restart the login session; warn the user to save work.

<!-- MANUAL: Add project-specific notes below this line -->

- **Commit and push all task work when it is done.** Include all related
  project changes in the completed task commit(s), then push them; do not leave
  finished task work only in the local working tree. Run the commit and push
  explicitly; do not rely on auto-commit or post-commit hooks to complete either
  step. CI cache builds and the `/etc/nixos` flake pin resolve revisions on the
  remote.

- **After each Mandir push, sync the parent flake and watch remote builds.**
  Update `/etc/nixos`'s `external/mandir` submodule pointer and `flake.lock` to
  the pushed Mandir revision, then commit and push the parent change. Watch
  only the Mandir Cachix build, since its cached closure is what avoids local
  compilation; do not start a redundant CI watcher. Report Cachix completion or
  failure, and never switch/restart the system unless the user explicitly asks.

- **Baked-in defaults are authoritative.** User preferences and setup values
  must live in tracked project defaults, examples, or fixtures—not be read from
  `/home/tlh/.config/mandir` to guide workspace changes. Never write workspace
  changes into that user config directory. Touch it only when explicitly asked
  to migrate or comment existing files; keep those files commented so the
  project's tracked defaults determine the setup.
