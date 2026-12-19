---
description: Re-bless generated mandir docs, completions or golden profile fixtures
argument-hint: "[docs|golden|completions]"
---

Regenerate drift-gated artifacts after changing actions/defaults:
- docs/man: `MANDIR_BLESS_DOCS=1 nix develop --command cargo test -q -p mctl --lib actions::tests::docs_embed_the_current_action_reference`, then run the same test without the env var to confirm.
- golden profiles: `MSHELL_BLESS_GOLDEN=1 nix develop --command cargo test -p mshell-config real_profile_round_trips_byte_stable`, then full `cargo test -p mshell-config`.
- completions: run `./contrib/completions/generate.sh` if needed, then `./contrib/completions/generate.sh --check`.
Focus on `$ARGUMENTS` when given; report changed tracked files.
