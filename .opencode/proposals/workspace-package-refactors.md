# Proposed Workspace Package Refactors

Status: proposals only; no code or package boundaries changed.

## Evidence from the current workspace

- `mshell-frame` is the largest shell crate: approximately 112k Rust LOC in 384
  files. Its menus account for about 66k LOC and bars about 22k LOC.
- `mshell-frame` declares 23 workspace dependencies.
- `mshell-settings` is approximately 61k Rust LOC and declares 22 workspace
  dependencies. Its source tree is already grouped by settings feature.
- `mshell-utils` is approximately 9k Rust LOC and declares 10 workspace
  dependencies, including services, session, and privileged functionality.
- The manifest dependency graph appears acyclic. High fan-out and oversized UI
  hubs are the clearest complexity signals; crate count alone is not.

## Proposed sequence

### 1. Map and isolate `mshell-frame` UI domains

**Opportunity:** Menus and bars dominate the crate, while timers, storage,
screen-time, and other auxiliary surfaces also live there.

**Proposal:** First draw module-level dependency maps for menus and bars,
identify what they share with frame composition, then extract one cohesive,
low-coupling domain behind a narrow internal interface. Consider a separate
crate only if the interface does not require reaching back into
`mshell-frame`.

**Expected benefit:** Smaller ownership surfaces and less dependency fan-out
for changes that affect only one UI domain.

**Risks:** Shared GTK/Relm4 state, private frame types, and bar/menu lifecycle
coordination may make a crate split more expensive than a module extraction.
Do not split merely to reduce LOC or make the crate count look cleaner.

### 2. Narrow `mshell-settings` integrations

**Opportunity:** The settings crate has broad access to 22 workspace crates,
despite already having feature-oriented source directories.

**Proposal:** Inventory dependency use by settings page. Move integration
operations behind narrow page-facing interfaces and remove dependencies that
are only transitively convenient. Keep the page organization inside the
existing crate unless a clear independent ownership boundary emerges.

**Expected benefit:** Lower coupling and faster reasoning about settings-page
changes without creating a crate per page.

**Risks:** Settings actions may intentionally coordinate shared state; avoid
introducing abstractions that only rename existing calls.

### 3. Reclassify `mshell-utils` by responsibility

**Opportunity:** The `utils` crate depends on 10 workspace crates, including
several stateful or service-oriented crates.

**Proposal:** Classify each module as a pure helper, app/launch integration,
process/session operation, or privileged/service operation. Keep genuinely
shared pure helpers in `mshell-utils`; move cohesive stateful responsibilities
to their owning domain only when the resulting dependency direction is clear.

**Expected benefit:** Make the “utils” layer less of a catch-all and reduce
unnecessary dependency edges.

**Risks:** Small extra crates can increase workspace and build-group
complexity. Prefer moving code into already-existing owners where appropriate.

## Guardrails

1. Reconfirm every candidate against actual imports and build-group boundaries
   before editing.
2. Make one boundary change at a time; preserve public behavior and APIs.
3. Prefer module extraction before crate extraction.
4. Avoid merging focused small crates solely because they are small.
5. Verify with formatting, applicable static gates, and remote CI; do not run
   local Mandir/mshell compilation or restart the live shell.
