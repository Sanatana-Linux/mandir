<!-- Parent: ../AGENTS.md -->

# Input event handling

This directory translates compositor input events into policy: keyboard, pointer, gestures, switch events, hit testing, and hot corners. `input/` owns lower-level Smithay input/grab state.

## Invariants
- Keep event policy here and device/grab mechanics in the sibling `input/` module.
- Preserve focus, hit-test, and grab ordering; factor pure decisions into testable helpers when possible.
- Hot-corner coverage is in `hot_corner_tests.rs`; avoid tests requiring a live compositor when a pure test suffices.

## Checks
- Never run a local compositor or restart the user's session. Do not run local Cargo builds/tests; use formatting, static gates, and `git diff --check`. CI runs compilation/tests remotely.
