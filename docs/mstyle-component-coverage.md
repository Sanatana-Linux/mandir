# mstyle component coverage

`mstyle/scss/` is the single source for the complete mshell stylesheet and
shared, opt-in GTK component families. This table maps every component in the
[shadcn/ui Base catalog](https://ui.shadcn.com/docs/components) to a GTK
counterpart. It describes styling/presentation only: GTK owns widget behavior,
composition, accessibility, and layout.

Solid Glass is a source of shared material/state styling only—not a second
widget inventory. Its edge rim, hairline, smoked elevation, and unified
hover/selected/active state are adapted in
`mstyle/scss/05-surfaces/_solid_glass.scss`. The
[Solid Glass source](https://github.com/deeplethe/solid-glass/blob/main/src/solid-glass.css)
is MIT-licensed; attribution and the license are retained in
`mstyle/SOLID-GLASS-LICENSE`. shadcn is a component/interaction reference, not
a React or Tailwind dependency.

“Shared” identifies a reusable selector or family. “Existing” means the
complete moved mshell stylesheet already styles that GTK pattern, but it is
not yet a reusable mstyle API. “Conditional” is a presentation hook for a
pattern only when a real shell surface needs it. Existing and conditional
entries should cite the concrete consumer or source rule; neither claims a
dedicated reusable component.

| shadcn component | GTK counterpart | Coverage |
|---|---|---|
| Accordion | `GtkExpander` / disclosure row | Shared `.mstyle-accordion` |
| Alert | Inline callout/status row | Shared `.mstyle-alert` |
| Alert Dialog | Destructive confirmation window | Existing dialog styling |
| Aspect Ratio | Constrained media container | Shared frame; GTK owns allocation |
| Attachment | File/media row with progress/actions | Shared `.mstyle-attachment` |
| Avatar | Image or initials fallback | Shared `.mstyle-avatar` |
| Badge | Status/count label | Shared `.mstyle-badge` |
| Breadcrumb | Hierarchical location labels | Shared `.mstyle-breadcrumb` |
| Bubble | Message bubble | Shared `.mstyle-bubble` |
| Button | `GtkButton` variants and sizes | Shared `.mstyle-button` default/accent/secondary/outline/ghost/destructive/link variants and size classes |
| Button Group | Joined buttons | Shared `.mstyle-button-group` |
| Calendar | `GtkCalendar` | Existing calendar styling; shared surface |
| Card | Grouped surface | Shared `.mstyle-card` |
| Carousel | Media/gallery navigation | Conditional `.mstyle-carousel` frame |
| Chart | Plot, legend, tooltip | Shared semantic series roles; rendering is app-owned |
| Checkbox | `GtkCheckButton` | Shared native control family |
| Code Block | Monospace code/log surface | Shared `.mstyle-code-block` |
| Collapsible | `GtkRevealer` / disclosure row | Shared `.mstyle-disclosure` |
| Combobox | `GtkComboBox` / `GtkDropDown` | Shared native control family |
| Command | Search field and result list | Shared `.mstyle-command` and result rows |
| Context Menu | `GtkPopoverMenu` | Existing menu styling; shared menu-item state |
| Data Table | `GtkColumnView` / structured rows | Shared table header/row/cell styles |
| Date Picker | Entry plus calendar popover | Shared `.mstyle-date-picker` surface |
| Dialog | `GtkWindow` / `GtkDialog` | Existing dialog styling; shared `.mstyle-dialog` |
| Direction | GTK text direction | N/A: behavior/provider, not a visual component |
| Drawer | Edge-attached panel | Shared `.mstyle-drawer`; GTK owns presentation |
| Dropdown Menu | GTK menu/dropdown | Existing menu styling; shared menu-item state |
| Empty | Empty-state illustration/copy/action | Shared `.mstyle-empty` |
| Field | Label/control/help/error group | Shared field-group/help/invalid styles |
| Hover Card | Rich transient preview | Shared `.mstyle-hover-card`; use conditionally |
| Input | `GtkEntry` | Shared native control family |
| Input Group | Entry with addon/action | Shared `.mstyle-input-group` |
| Input OTP | Segmented authentication entries | Shared entry treatment; conditional flow |
| Item | Composable list row | Shared `.mstyle-item` |
| Kbd | Shortcut keycap | Shared `.mstyle-kbd` and existing key styles |
| Label | Form label | Shared `.mstyle-label` |
| Marker | Status marker / labeled separator | Shared `.mstyle-marker` |
| Menubar | `GtkPopoverMenuBar` | Shared `.mstyle-menubar`; no current menubar surface |
| Message | Message/transcript row | Shared `.mstyle-message` |
| Message Scroller | Transcript viewport | Shared `.mstyle-message-scroller`; behavior app-owned |
| Native Select | Native choice control | Shared dropdown/combobox family |
| Navigation Menu | Grouped navigation links | Shared `.mstyle-navigation-menu` |
| Pagination | Page controls | Shared `.mstyle-pagination`; use for data views |
| Popover | Anchored transient panel | Shared `.mstyle-popover` and existing styling |
| Progress | `GtkProgressBar` | Shared `.mstyle-progress` |
| Questionnaire | Multi-step onboarding flow | Conditional `.mstyle-questionnaire` |
| Radio Group | Grouped `GtkCheckButton`s | Shared native control family |
| Resizable | Splitter/resize handle | Shared `.mstyle-resize-handle`; GTK owns behavior |
| Scroll Area | `GtkScrolledWindow` | Existing scroll styling; shared surface hook |
| Select | `GtkDropDown` | Shared native control family |
| Separator | `GtkSeparator` | Shared native control family |
| Sheet | Supplemental modal/edge panel | Shared `.mstyle-sheet` |
| Sidebar | Navigation rail/list | Shared sidebar-item state plus existing sidebar styling |
| Skeleton | Loading placeholder | Shared `.mstyle-skeleton` |
| Slider | `GtkScale` | Shared native control family |
| Spinner | `GtkSpinner` | Shared spinner color plus existing styling |
| Switch | `GtkSwitch` | Shared native control family |
| Table | Structured rows/columns | Shared table header/row/cell styles |
| Tabs | `GtkNotebook` / tabbed stack | Shared `.mstyle-tabs` / `.mstyle-tab` |
| Textarea | `GtkTextView` | Shared native control family |
| Toast | Non-modal notification | Existing toast/notification styling |
| Toggle | Checkable `GtkButton` | Shared `.mstyle-toggle` |
| Toggle Group | Segmented checkable buttons | Shared `.mstyle-toggle-group` and existing `.ok-segmented` |
| Tooltip | GTK tooltip | Existing theme styling; shared tooltip surface |
| Trace | Structured diagnostic rows | Conditional `.mstyle-trace-row` |
| Typography | GTK labels/Pango | Shared semantic label roles plus existing tokens |

The reusable notification card and bar pill classes are
`.mstyle-notification-card` and `.mstyle-bar-pill`;
they are only active under an opted-in `.mstyle-root`. Native control rules
also require explicit markers (`.mstyle-field`, `.mstyle-check`,
`.mstyle-radio`, `.mstyle-switch`, `.mstyle-slider`, `.mstyle-separator`), so opting in a window
does not restyle every native descendant. Standard bar-pills keep their
layout, island mode, and hidden-drawer geometry in the bar stylesheet.

## GTK 4 widget-family inventory

This is a breadth inventory, not a promise to skin every GTK type. “Shared
primitive” means marker-scoped styling in `_primitives.scss` or a primitive
partial; “shared pattern” means a composition in `_mstyle_components.scss`;
“consumer-owned” leaves detailed layout/state to an application.

| GTK family | Status and evidence |
|---|---|
| Buttons, toggles, menu buttons | Shared primitive: `_03-primitives/_buttons.scss`, `_menu_button.scss`; consumer-owned variants in `04-components/` |
| Entry, text view, spin button | Shared primitive: marker-scoped field rules in `_primitives.scss`; entry/text composition in `_mstyle_components.scss` |
| Check button / grouped radio | Shared primitive: `.mstyle-check` / `.mstyle-radio` in `_primitives.scss`; GTK grouped check buttons retain native behavior |
| Switch | Shared primitive: `.mstyle-switch` in `_primitives.scss`; paint in `_03-primitives/_switch.scss` |
| Scale / level bar / progress bar | Shared primitive: `.mstyle-slider` in `_primitives.scss`; progress in `_03-primitives/_progress_bar.scss`; other range rendering intentionally native |
| Drop-down, combo, list choice | Shared primitive: `_03-primitives/_dropdown.scss`; choice behavior intentionally native |
| Calendar / date selection | Shared primitive: `_03-primitives/_calendar.scss`; popover composition in `_mstyle_components.scss` |
| List, grid, column view, tree | Shared pattern: table/list row selectors in `_mstyle_components.scss`; model, selection, virtualization consumer-owned |
| Notebook, stack, paned | Shared pattern: `.mstyle-tabs` and `.mstyle-resizable` in `_mstyle_components.scss`; page/split behavior native |
| Expander / revealer | Shared pattern: `.mstyle-accordion` / `.mstyle-disclosure` in `_mstyle_components.scss`; reveal behavior native |
| Scrolled window / viewport | Shared primitive: `_03-primitives/_scrolled_window.scss`; content sizing consumer-owned |
| Popover, tooltip, dialog, window | Shared patterns and existing consumer rules: `_mstyle_components.scss`, `06-windows/`; placement/lifecycle GTK-owned |
| Image, picture, icon, media | Shared primitive for image treatment: `_03-primitives/_image.scss`; media rendering consumer-owned |
| Label, link, text formatting | Shared semantic roles in `_mstyle_components.scss` and `01-tokens/`; text layout intentionally native |
| Spinner / animated progress | Shared primitive: `_03-primitives/_spin.scss`; animation intentionally native |
| Separator | Shared primitive: `.mstyle-separator` in `_primitives.scss` |
| Panes, frames, boxes, overlays, fixed | Consumer-owned layout; shared surface patterns only where marked |
| Drag-and-drop, gestures, shortcuts, accessibility objects | N/A: behavior/input infrastructure, not visual families |
| Native file chooser, print, color/font dialogs | Intentionally native; no shared mstyle skin claimed |

GTK documents `:focus-visible` as a supported selector. Opted-in marked
check/radio/switch/slider controls now have a shared focus indicator in
`_primitives.scss`; rendered behavior remains unverified pending live visual
comparison.

The shared Solid Glass variants are `.mstyle-glass-card`,
`.mstyle-glass-field`, `.mstyle-ink-button`, and `.mstyle-glass-button`.
Both mgreet and the lock screen select the glass-card and glass-field variants;
mgreet's submit control uses the ink-button variant and the lock screen's
password-mode toggle uses glass-button. Those variants own surface fills,
borders, shadows, and interaction states. Consumers keep scale-aware sizing,
layout, animations, text-node handling, and authentication states.

This is a visual mapping, not a claim that GTK has a widget equivalent for
every web composition. Missing behavior remains in application code; new
visual patterns should be added as shared component families under
`mstyle/scss/04-components/`, not as isolated per-screen overrides. Verify
GTK parsing in remote CI and rendered behavior in a live shell before claiming
runtime compatibility.

The “Capture current as” layout row in `mshell-settings` opts into `.mstyle-root`,
`.mstyle-field`, `.mstyle-button`, and `.mstyle-card`. `mgreet` directly depends
on `mstyle`; `mgreet/src/style.rs` loads `mstyle::compiled_css()` into its
display-global provider before its own stylesheet, then selects
`.mstyle-glass-card`, `.mstyle-glass-field`, and `.mstyle-ink-button`.

The lock screen is not a separate GTK process or stylesheet consumer:
`mshell-core` depends on both `mshell-lockscreen` and `mstyle`, launches
the lock-screen manager and the style manager, and `mstyle` installs
`compiled_css()` as a display-global provider. GTK therefore applies those
rules to lock-screen widgets on the same display; `mshell-lockscreen` does not
need to import `mstyle` itself. The lock screen selects the glass card/field
variants plus `.mstyle-glass-button` for its password-mode toggle. Its entry
wrapper remains consumer-specific because it hosts the GTK entry and eye icon
together. Wallpaper, monitor scale, animations, and authentication/fingerprint
states remain consumer-owned.
