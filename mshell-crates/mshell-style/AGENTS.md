<!-- Parent: ../AGENTS.md -->

# mshell-style

The complete SCSS source lives under `mstyle/scss/` and is compiled by `mstyle/build.rs`. This crate re-exports that compiled stylesheet while owning GTK provider order, theme reloads, and user overrides.

## Invariants
- Edit SCSS source, not generated/runtime CSS. Use existing design tokens and component conventions; avoid hard-coded palette values.
- Preserve selector scoping and GTK specificity behavior. Keep changes consistent with shared component states.
- The stylesheet is a build input, so runtime appearance cannot be confirmed from a source-only check.

## Checks
- Do not compile or run shell tests locally. Run `scripts/design-lint.sh` and `git diff --check`; use live visual verification for appearance changes without restarting the user's session. CI performs builds/tests remotely.
