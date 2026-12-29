<!-- Parent: ../AGENTS.md -->

# Layout integration

This module connects compositor state to layout behavior. The algorithms themselves belong to `mandir-layouts/`; `snapshot_tests.rs` records compositor-facing geometry expectations.

## Invariants
- Put algorithm changes in `mandir-layouts/`, not in this integration layer.
- Treat snapshot changes as intentional geometry/API changes: inspect the fixture diff rather than blindly blessing it.
- Keep layout decisions deterministic and testable without a live compositor.

## Checks
- Local Cargo compilation/tests are prohibited by the remote-build policy. Use formatting, static gates, and `git diff --check`; CI verifies snapshots and tests remotely.
