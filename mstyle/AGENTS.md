<!-- Parent: ../AGENTS.md -->

# mstyle

Shared GTK-compatible design tokens and opt-in SCSS primitives. The crate compiles `scss/main.scss` with Grass and exposes the CSS through `compiled_css()`; `mshell-style` assembles it with shell CSS and owns GTK provider order, theme reloads, and user overrides.

## Invariants

- Scope component selectors under `.mstyle-root` so the library cannot restyle existing GTK screens unless a caller opts in.
- Map semantic roles to the established palette custom properties. Keep palette generation and sidecar persistence in `mshell-theme`.
- Use GTK CSS selectors/properties and the shared token scales; browser CSS, React markup, and Tailwind utilities are not portable.
- Do not migrate existing buttons, system-status, greeter, or lock-screen styles as collateral work. `mgreet` retains its separate stylesheet/provider precedence.

## Checks

- `scripts/design-lint.sh`, `cargo fmt --all -- --check`, and `git diff --check` are safe local checks.
- Do not run local builds or tests; CI owns compilation and GTK parser tests.
- New or adopted primitives require live visual comparison in the shell before claiming compatibility; never restart the user's session without explicit authorization.
