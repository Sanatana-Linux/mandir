---
description: Verify a mandir/mshell UI change in the live session safely
argument-hint: "[area]"
---

Load the `mandir-live-verify` skill and verify the change for `$ARGUMENTS` against the running session without disrupting the user desktop. Use `mctl get layers|clients|state|monitors`, `mshellctl`, and `grim` + `magick` pixel probes; capture wallpaper comparison when needed. Never restart/log out of the mandir session without explicit confirmation. If a short debug mshell restart is needed, warn first, run stop/debug/start in one shell command, and restore `mshell.service`; always restore `mshellctl bar hide-all` after reveal tests. Report observed evidence (pixels, geometry, layer/spacer state), not assumptions.
