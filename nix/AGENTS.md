<!-- Parent: ../AGENTS.md -->
<!-- Generated: 2026-12-19 | Updated: 2026-12-19 -->

# nix

## Purpose
Nix flake packaging and modules.

## Key Files
- nix/default.nix, nix/lib.nix, nix/nixos-modules.nix, nix/hm-modules.nix

## Subdirectories
- flake.nix — flake inputs/outputs (packages, devShell, NixOS/HM modules, checks)
- nix/default.nix — buildRustPackage derivation and dependencies

## For AI Agents
- Format Nix with `nix fmt` (alejandra); do not reformat unrelated Nix files in a commit.
- `devShells.default` adds rust-analyzer/clippy; `checks.nixos-module` evaluates `programs.mandir.enable`.
- Deployment is managed from `/etc/nixos` (bagalamukhi host), not by editing nixos config here.

## Dependencies
- Internal: root `AGENTS.md`, `.opencode/rules/` project rules, durable context in `.opencode/context/`.
- External: see `.opencode/rules/nix-build.md` and `.opencode/rules/rust-workspace.md`.

<!-- MANUAL: Add nix-specific notes below this line -->
