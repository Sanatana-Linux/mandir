# Nix Build Rules — mandir

Project-specific rules for the Nix flake, dev shell, and build tooling.

> Project-specific rules for mandir — Nix flake and cargo builds

## Dev Shell

- `flake.nix` exports `packages.default` (the mandir package built by `nix/`) and `devShells.default` (that package with `rust-analyzer` and `clippy` added). Use `nix develop --command <cmd>` for cargo commands when the host shell lacks GTK 4.20+ or the pinned toolchain.
- GTK shell crates use `gtk4-rs` 0.11 with the `v4_20` feature and require GTK >= 4.20 to compile/link. Hosts older than that (e.g. Ubuntu 24.04) cannot link a workspace build; CI uses an Arch container for this reason.
- The flake also exposes `nixosModules.mandir` / `homeManagerModules.mandir` and an evaluation-only `checks.nixos-module`; check module changes with `nix flake check` or `nix build .#checks.x86_64-linux.nixos-module`.
- Format Nix with `nix fmt` (alejandra). Do not reformat unrelated Nix files in the same commit.

## Cargo in This Repo

- Always pass `--locked` to cargo subcommands that resolve dependencies (`build`, `check`, `clippy`, `test`, `run`) so `Cargo.lock` is authoritative. Do not hand-edit `Cargo.lock`; change `Cargo.toml` and let cargo regenerate it, or use `cargo update -p <crate>` deliberately.
- Build one binary while iterating: `cargo build --locked -p mandir` or `-p mshell`. Full workspace builds are large; reserve `--workspace` for final checks.
- CI builds in build groups (`scripts/build-groups.sh`), not one `--workspace` invocation. When you add/remove a member or change a feature, run `./scripts/build-groups.sh --check`, `./scripts/test-build-groups.sh`, and `./scripts/build-groups.sh each cargo check --locked`.
- Wasm plugins target `wasm32-wasip2` through `mplugin-sdk/Cargo.toml`. The WIT files `mplugin-sdk/wit/world.wit` and `mshell-crates/mshell-plugin-host/wit/world.wit` must stay byte-identical (`cmp`). Fixtures are built with `./scripts/build-wasm-fixtures.sh`; wasm-gated tests use `MANDIR_REQUIRE_WASM_FIXTURES=1`.
- The `mshell` feature set includes `wasm-plugins`; clippy is run for `-p mshell -p mshell-frame -p mshell-plugin-ui -p mshell-plugin-host --features mshell/wasm-plugins,mshell-plugin-ui/wasm`.

## Gates That Mirror CI

`just check` is the local mirror of `.github/workflows/ci.yml`. It runs, in order:

- `cargo fmt --all -- --check`
- build-group checks and `cargo clippy ... -- -D warnings`
- wasm fixture build, WIT comparison, `wasm32-wasip2` clippy
- `scripts/design-lint.sh`, `scripts/test-gate-regressions.py`, `scripts/docs-drift.py`
- `scripts/test-panic-baseline-guard.sh`, `scripts/panic-ratchet.sh`
- `scripts/test-file-size-gate.sh`, `scripts/file-size-gate.sh`
- `bash -n install.sh`, install/retirement script tests
- `cargo build --locked -p mctl -p mshellctl -p mdots`
- `./contrib/completions/generate.sh --check`
- `mctl check-config --strict --config mandir/src/config.example.conf`
- `cargo test --workspace --locked`
- fuzz target check/tests and fuzz rustfmt

For a focused change, run the relevant subset before pushing: fmt, clippy on touched crates, the crate tests, plus any gate that covers the touched files (design lint for `mshell-crates/`, panic ratchet/file-size gate for Rust code, docs-drift for docs, config validation for `mandir-config`/example config).

## Deployment (only when asked)

The repo is a standalone flake; the machine configuration lives in `/etc/nixos` (where `external/mandir` is a submodule). The deploy flow for this machine is:

1. Commit and push the mandir branch.
2. In `/etc/nixos`: bump the submodule (`git add external/mandir`) and `nix flake lock --update-input mandir`, commit.
3. Run `nixos-rebuild switch --flake /etc/nixos#bagalamukhi --impure --sudo` (never prefix with `sudo`), wait for it to finish, and verify `/run/current-system`.

A switch restarts `mshell` and may restart the login session — tell the user to save work and never kill the rebuild mid-flight. Never write `wallpaper_dir` or change the wallpaper as a side effect of a build/test.
