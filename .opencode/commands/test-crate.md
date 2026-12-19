---
description: Run tests for one mandir crate
argument-hint: "<crate> [test-filter]"
---

Run `nix develop --command cargo test --locked -p $ARGUMENTS` in the mandir workspace and report the test result summary and any failures. Use the crate name as the first argument and the test filter after it when needed.
