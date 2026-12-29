<!-- Parent: ../AGENTS.md -->

# Input state and grabs

The input module owns lower-level input integration, including `grabs.rs` and `touch.rs`. Sibling `input_handler/` owns event-to-action policy.

## Invariants
- Keep Smithay device/grab state and lifecycle here; route policy decisions through `input_handler/`.
- Changes to focus or grab behavior must preserve the relationship between active grab, focused surface, and compositor state.
- Prefer pure helper tests for decisions; do not require live devices for logic that can be isolated.

## Checks
- Do not compile or run local Mandir tests. Use formatting, relevant static repository gates, and `git diff --check`; CI handles builds and tests remotely.
