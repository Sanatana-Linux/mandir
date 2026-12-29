<!-- Parent: ../AGENTS.md -->

# mshell-config

Owns shell configuration schema, defaults, persistence, migrations, and profile/config utilities. Widget schema/default ownership is here; presentation is in `mshell-frame`.

## Invariants
- Keep schema, defaults, serialization, and migration behavior aligned. Persisted-format changes need migration and fixture coverage.
- Do not treat live user config as project defaults; tracked examples and fixtures are authoritative.
- Profile golden fixtures are generated artifacts; follow the parent guidance before blessing or editing them.

## Checks
- Local Cargo tests/builds are prohibited. Use formatting, relevant static gates, and `git diff --check`; CI verifies tests remotely. Do not run the golden bless command locally.
