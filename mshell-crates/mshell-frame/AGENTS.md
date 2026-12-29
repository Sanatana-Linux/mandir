<!-- Parent: ../AGENTS.md -->

# mshell-frame

Owns the GTK frame surfaces and much of the interactive shell UI: bars, widgets, menus, dock, and related window components.

## Invariants
- `FrameSpacer` owns the exclusive zone; `ReserveHeight { reserve, band, full }` coordinates visible bands and reserved space.
- Hidden strip surfaces collapse to the edge hover band so layer blur does not create a visible blurred band.
- “All bars” operations must target each monitor's frame. Keep GTK wiring thin and isolate decisions in pure helpers.
- Follow `DESIGN.md` and `scripts/design-lint.sh`; do not move service/config ownership into this crate.

## Checks
- Do not compile/test mshell locally or restart the live shell. Run applicable static checks and `git diff --check`; visual changes require the `mandir-live-verify` workflow without disrupting the user's session. CI builds/tests remotely.
