---
description: Run mandir formatting, clippy and targeted tests
argument-hint: "[crate ...]"
---

Run the mandir check gate for the current working tree. If crates are given in `$ARGUMENTS`, run `cargo fmt --all -- --check`, `cargo clippy` for those crates plus workspace targets with `-D warnings`, and `cargo test --locked -p <crate>` for each; otherwise run `just check` (full CI mirror) and report each gate result. Use `nix develop --command ...` when the host shell lacks the pinned toolchain/GTK 4.20+. Do not skip failing gates.
