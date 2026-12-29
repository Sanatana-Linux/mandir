# GTK design system

`mstyle` is the single source of truth for the complete mshell SCSS tree and the shared GTK design system. It compiles `mstyle/scss/main.scss`; `mshell-style` re-exports that CSS and retains GTK provider order, theme reload, and user CSS. `mgreet` remains independent. The `.mstyle-root` family is additive and opt-in; the moved application stylesheet continues to style the existing shell as before.

## Material and component rules

The material layer in `05-surfaces/_solid_glass.scss` adapts Solid Glass's edge rim, hairline, under-shadow, neutral smoked pane, and elevation ladder. Shared component states use the same surface roles rather than inventing a new treatment for each widget. Semantic roles and geometry belong in tokens; component files consume them. Keep GTK widgets and GTK CSS semantics—React, Radix, Tailwind, and browser behavior are not portable.

Solid Glass source reference: [deeplethe/solid-glass](https://github.com/deeplethe/solid-glass), stylesheet [src/solid-glass.css](https://github.com/deeplethe/solid-glass/blob/main/src/solid-glass.css), MIT copyright DeepLethe (2026); the applicable license text is retained in `mstyle/SOLID-GLASS-LICENSE`. The shadcn component and variant references are the [component catalog](https://ui.shadcn.com/docs/components) and [Base Button source](https://github.com/shadcn-ui/ui/blob/main/apps/v4/registry/bases/base/ui/button.tsx), MIT copyright shadcn (2023). Button variants/sizes are translated into GTK CSS classes; no React/Tailwind implementation is included.

## Component coverage

The [shadcn Base component coverage matrix](mstyle-component-coverage.md)
maps the full catalog to GTK counterparts and distinguishes shared mstyle
selectors from existing shell styling and conditional patterns. It is a
visual mapping, not a claim that GTK has a web-component equivalent for every
interaction or composition.

## Compatibility gates

The existing `mshell-style` provider order remains base (GTK user priority), theme (+1), theme attributes (+2), then user CSS (+3). `mgreet` remains independent with its defaults → matugen → admin precedence. Moving the stylesheet does not establish visual compatibility: live comparison of buttons, system-stats popup, greeter, and lock screens is required before claiming no regression. No local Cargo/Nix build or runtime visual check was performed for the migration.
