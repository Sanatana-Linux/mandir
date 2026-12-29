<!-- Parent: ../AGENTS.md -->

# Rendering

Custom render elements and GPU-oriented helpers live here: blur, rounded borders/solids, shadows, capture, HDR/color helpers, and shader caching. Device frame assembly is in `backend/udev/render_elements*`.

## Invariants
- Keep rendering helpers focused on element construction or GPU work; frame scheduling and backend lifecycle belong to `backend/`.
- For shader math, add/update a CPU reference test where practical. Preserve existing blend/color-space and damage semantics.
- Visual changes (including layer blur) need pixel/runtime verification through the project workflow; never restart the running compositor.

## Checks
- Do not compile or run local Mandir tests. Run only static checks such as formatting and relevant repository gates, plus `git diff --check`; CI performs builds/tests remotely.
