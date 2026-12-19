---
description: Update stock mandir config/binds defaults and commented mirrors
argument-hint: "[key=value ...]"
---

For mandir config default changes: edit `mandir-config/src/stock-settings.conf` (or `stock-binds.conf`), regenerate the fully commented mirror `mandir/assets/default-config.conf` (or `default-binds.conf`) by prefixing every non-empty line with `# `, update `mshell/examples/profiles/*.yaml` and golden fixtures when defaults affect shell config, re-bless with `MSHELL_BLESS_GOLDEN=1 cargo test -p mshell-config real_profile_round_trips_byte_stable`, then run `mandir-config` and `mshell-config` tests plus `mctl check-config --strict --config mandir/src/config.example.conf`. Do not hand-edit only the generated mirror.
