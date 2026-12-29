<!-- Parent: ../AGENTS.md -->

# mshell-style

SCSS source under `scss/` is compiled into the crate by `build.rs`; `main.scss` imports the layered token, primitive, component, surface, and window styles.

## Invariants
- Edit SCSS source, not generated/runtime CSS. Use existing design tokens and component conventions; avoid hard-coded palette values.
- Preserve selector scoping and GTK specificity behavior. Keep changes consistent with shared component states.
- The stylesheet is a build input, so runtime appearance cannot be confirmed from a source-only check.

## Checks
- Do not compile or run shell tests locally. Run `scripts/design-lint.sh` and `git diff --check`; use live visual verification for appearance changes without restarting the user's session. CI performs builds/tests remotely.
