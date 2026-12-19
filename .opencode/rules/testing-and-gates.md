# Testing and Gates — mandir

Project-specific rules for tests, generated files, and CI gates.

> Project-specific rules for mandir — tests, snapshots, and CI gates

## Test Strategy

- Run the narrowest thing that proves the change, then the affected packages, then the workspace when practical: `cargo test --locked -p <crate>` → `cargo test --locked -p a -p b` → `cargo test --workspace --locked`.
- Unit tests belong inline (`#[cfg(test)] mod tests`) or in a sibling `<module>_tests.rs` declared as `#[path = "<module>_tests.rs"] #[cfg(test)] mod <module>_tests;` (that order keeps `scripts/panic-ratchet.sh` from counting test code).
- Snapshot tests use `insta`: layout snapshots live under `mandir/src/layout/snapshot_tests.rs` and `mandir/src/tests/snapshots/`. Review `.snap` diffs; accept with `cargo insta review` only when the new geometry/state is intended.
- Some compositor integration tests need a live Wayland/GL environment; in `nix develop` they can fail with `Display::new: NoWaylandLib` — that is the environment, not the code. Pure unit tests still must pass; don't blanket-ignore failures without checking the message.
- Keep decision logic testable without GTK/sockets/compositor: reducer over plain structs, queued writes, CPU-side reference implementations for GLSL math.

## Generated and Blessed Files

Several artifacts are generated and drift-gated; update them when the source changes:

| Change | Regenerate / verify |
|--------|---------------------|
| Action catalogue / bind docs / man pages | `MANDIR_BLESS_DOCS=1 cargo test -q -p mctl --lib actions::tests::docs_embed_the_current_action_reference`; run `cargo test -q -p mctl --lib actions::tests::docs_embed_the_current_action_reference` un-blessed to confirm |
| Completions / mdots man page | `./contrib/completions/generate.sh --check` (generate when changing CLI flags/help) |
| Shell profile/default fixtures | `MSHELL_BLESS_GOLDEN=1 cargo test -p mshell-config real_profile_round_trips_byte_stable`; then full `cargo test -p mshell-config` |
| Stock settings/binds defaults | Edit `mandir-config/src/stock-*.conf`, regenerate commented `mandir/assets/default-*.conf`, update example profiles, re-bless fixtures, run `mandir-config` + `mshell-config` tests |
| Wasm WIT | Keep `mplugin-sdk/wit/world.wit` and `mshell-crates/mshell-plugin-host/wit/world.wit` identical; `./scripts/build-wasm-fixtures.sh` |
| Docs | `mkdocs build --strict` (CI runs it; `exclude_docs` must list non-site notes); `scripts/docs-drift.py` |

## CI Gates to Keep Green

- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; shell clippy with wasm features; wasm32-wasip2 clippy for `mplugin-sdk`.
- Build groups: `./scripts/build-groups.sh --check`, `./scripts/test-build-groups.sh`, `./scripts/build-groups.sh each cargo check --locked`.
- `scripts/design-lint.sh` (mshell-crates forbidden patterns; rules documented in `mshell-crates/mshell-frame/DESIGN.md §15` — tighten the grep or carve an exception there, don't loosen a rule to go green).
- `scripts/panic-ratchet.sh`, `scripts/panic-baseline-guard.sh`, `scripts/file-size-gate.sh`, `scripts/test-*.sh`, `scripts/test-gate-regressions.py`.
- `./contrib/completions/generate.sh --check`; `mctl check-config --strict --config mandir/src/config.example.conf`.
- `cargo test --workspace --locked`; fuzz manifest check/tests; `cargo fmt --manifest-path fuzz/Cargo.toml -- --check`.
- `just check` runs the full local mirror of `.github/workflows/ci.yml`. Use `cargo test --no-fail-fast` when collecting multiple failures.
- Fix test/gate failures rather than skipping/ignoring tests; if a baseline/limit must move, follow its trailer requirement (`PANIC-BASELINE-RAISE:`, `FILE-SIZE-RAISE:`) and explain why in the commit body.
