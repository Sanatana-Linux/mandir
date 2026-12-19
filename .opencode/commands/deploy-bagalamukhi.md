---
description: Deploy current mandir branch to bagalamukhi through /etc/nixos
argument-hint: "[commit message]"
---

Deploy the mandir working tree to host bagalamukhi:
1. Verify mandir build/tests for the change, then commit and push mandir main (exclude `.opencode/state/`, `target/`, screenshots, unrelated files).
2. In `/etc/nixos`, stage only `external/mandir` and `flake.lock`, update with `nix flake lock --update-input mandir`, and commit the bump.
3. Run `nixos-rebuild switch --flake /etc/nixos#bagalamukhi --impure --sudo` in the background, let it finish to completion (never kill it mid-flight), and confirm `/run/current-system`.
4. Warn the user to save open work beforehand: activation restarts mshell and may restart the login session; a new compositor binary requires re-login.
