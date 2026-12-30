<!-- Parent: ../AGENTS.md -->

# mstyle

Single source of truth for the full GTK-compatible stylesheet, opt-in SCSS primitives, and GTK runtime style management. The crate compiles `scss/main.scss` with Grass, exposes the CSS through `compiled_css()`, and owns GTK provider order, theme reloads, and user overrides.

## Invariants

- Scope component selectors under `.mstyle-root` so the library cannot restyle existing GTK screens unless a caller opts in.
- Map semantic roles to the established palette custom properties. Keep palette generation and sidecar persistence in `mshell-theme`.
- Use GTK CSS selectors/properties and the shared token scales; browser CSS, React markup, and Tailwind utilities are not portable.
- Preserve the moved shell stylesheet byte-for-byte except deliberate additive design-system work. `mgreet` composes this library with its consumer stylesheet while retaining base → matugen → admin provider precedence; keep greeter-only backdrop, scaling, animation, and login-state behavior consumer-owned.
- Add reusable pattern styling under `scss/04-components/` and keep Solid Glass's shared material/state rules under `scss/05-surfaces/`. Update `docs/mstyle-component-coverage.md` for every coverage change; do not mark application-only or conditional patterns as shared mstyle components.
- The shadcn Base catalog is the component inventory, not a source implementation target. Preserve GTK-native widget behavior and cite/license any adapted source; Solid Glass's MIT license is retained as `SOLID-GLASS-LICENSE`.

## Checks

- `scripts/design-lint.sh`, `cargo fmt --all -- --check`, and `git diff --check` are safe local checks.
- Do not run local builds or tests; CI owns compilation and GTK parser tests.
- New or adopted primitives require live visual comparison in the shell before claiming compatibility; never restart the user's session without explicit authorization.
