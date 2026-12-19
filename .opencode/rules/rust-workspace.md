# Rust Workspace Rules — mandir

Project-specific rules for the Cargo workspace at the repo root.

> Project-specific rules for mandir — Rust workspace conventions

## Workspace Shape

- Root `Cargo.toml` is a virtual workspace with many members: the compositor (`mandir`), config (`mandir-config`), layouts (`mandir-layouts`), CLI/IPC (`mctl`, `mshellctl`, `mpicker`, …), shell (`mshell`, `mshell-crates/*`), and wasm plugin crates (`mplugin-sdk`, `mshell-crates/mshell-plugin-*`).
- `rust-toolchain.toml` pins the toolchain; `Cargo.toml` declares `edition = "2024"`, `rust-version = "1.93"`. Do not downgrade either.
- `Cargo.lock` is committed. CI builds use `--locked`; pass `--locked` when running `cargo check`, `cargo clippy`, and `cargo test` so local and CI resolution match.
- Build groups matter: each group in `scripts/build-groups.sh` must compile without relying on feature unification from the whole workspace. When touching features, run `./scripts/build-groups.sh each cargo check --locked`.

## Lints and Unsafe

- Workspace lints set `unsafe_op_in_unsafe_fn = "deny"` and CI runs `cargo clippy --workspace --all-targets --locked -- -D warnings`. Fix lints; do not silence.
- Every unsafe op goes inside an explicit `unsafe {}` block, even inside `unsafe fn`, so the audited boundary is visible at the call site.
- Do not add `#[allow(clippy::...)]` (or crate-level `#[allow]`) without a comment explaining why it is legitimate. Existing allowances are documented in `mandir/src/main.rs` and `clippy.toml` (interior mutability allowlist for Smithay `Window` / `Output` handles).
- `clippy.toml` is project configuration, not a scratchpad: changes there affect the workspace gate.

## Panic Discipline and File Size

- A panic in `mandir` kills the compositor; in `mshell` it kills the shell. `scripts/panic-ratchet.sh` counts `.unwrap()` / `.expect(` / `panic!(` / `unreachable!(` / `todo!(` / `unimplemented!(` in non-test code and compares `.unwrap()`/`.expect(`/etc. against `scripts/panic-baseline.txt`.
- Prefer `Result` + logging/degrading at the call site. Raising the baseline requires the `PANIC-BASELINE-RAISE: <reason>` commit trailer; lowering it is always welcome.
- Large files are capped in `scripts/file-size-limits.txt` (`scripts/file-size-gate.sh`). Put new code into the submodule that owns it; raising a limit needs `FILE-SIZE-RAISE: <reason>`.
- Pure decisions belong in plain structs/reducers so they can be unit-tested without GTK, sockets, or a live Wayland compositor.

## Testing Placement

- Unit tests live inline in `#[cfg(test)] mod tests { ... }` at the bottom of the module, or in a sibling `<module>_tests.rs` declared exactly as:

```rust
#[path = "<module>_tests.rs"]
#[cfg(test)]
mod <module>_tests;
```

  That declaration order lets `scripts/panic-ratchet.sh` recognise the file as test code.
- Snapshot tests use `insta` (`*.snap` committed; `cargo insta review` to accept changes).
- Keep tests deterministic: no wall-clock sleeps, no live network, no real compositor required unless the test is gated on a display.
- Run the narrowest crate first: `cargo test --locked -p <crate> <filter>`, then the affected crates, then `cargo test --workspace --locked` before pushing.

## House Style

- Module-level docstrings explain *why* and the constraints/trade-offs, not a paraphrase of the function name. Line comments only where a hidden constraint or past bug makes the code surprising.
- Follow local naming and patterns: `PascalCase` types, `snake_case` functions/variables, `SCREAMING_SNAKE_CASE` consts.
- Error handling uses the crate's existing conventions; prefer `thiserror`/explicit error enums in libraries and structured logging (`tracing`) over `println!`/`eprintln!` in shipped paths.
- Don't add top-level scripts at the repo root; executable tooling belongs in `scripts/` or the appropriate component (per project constraints).
- Conventional commits: `feat(scope): ...`, `fix(scope): ...`, `chore(scope): ...`. The body explains *why* the change was made and what the alternative was, in plain prose.
