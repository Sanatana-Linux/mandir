# GTK design system

`mstyle` is the shared, opt-in foundation for GTK-compatible semantic roles and primitives. `mshell-style` remains the shell integration layer: it compiles/assembles the application stylesheet, installs providers, and owns reload and theme behavior. `mstyle` maps its roles to the existing shell palette variables; consumers outside the shell must define those palette variables before using the primitives.

## Four visual rules

1. **Finish at the edge:** use restrained outlines and highlights; avoid face-wide decorative gradients.
2. **Heavy, not airy:** keep translucent surfaces visually grounded and foreground content readable.
3. **Depth through hierarchy:** distinguish panels, cards, and overlays by surface weight.
4. **One state language:** make hover, active, selected, disabled, and focus states related variations of the same material.

Use semantic palette roles rather than hard-coded colors, and keep focus/status communication perceivable beyond hue alone.

## Component inventory and roadmap

Current opt-in primitives: button (default/accent, hover/active/focus/disabled), surface/card, field/input, badge/status, and progress. Apply only beneath `.mstyle-root`; this intentionally cannot restyle existing GTK controls by itself. Success and warning surfaces use the theme's tertiary and secondary container roles; they are aliases, not dedicated status palette colors.

Next candidates: icon button, toggle/segmented control, tooltip, menu item, dialog, tabs, and empty/loading states. Each should get GTK parser/static coverage and a live comparison against existing mshell controls before adoption. shadcn is an inventory and interaction-pattern reference only; GTK CSS and widgets are not browser CSS.

## Compatibility gates

The existing `mshell-style` provider order remains base (GTK user priority), theme (+1), theme attributes (+2), then user CSS (+3). `mgreet` remains independent with its defaults → matugen → admin precedence. These source-level invariants do not establish visual compatibility: live comparison of buttons, system-stats popup, greeter, and lock screens is required before claiming no regression. No Solid Glass or shadcn source/assets are copied; inspirations are not dependencies.
