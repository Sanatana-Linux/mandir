# Docs and User Config Rules — mandir

Project-specific rules for documentation, config reference, and contributor-facing files.

> Project-specific rules for mandir — documentation, mkdocs, and example config

## mkdocs

- The docs site is built from `docs/` with `mkdocs.yml` and validated strictly (`mkdocs build --strict`: broken links, anchors, omitted files all fail CI).
- `docs/README.md` is the contributor-facing folder index and is excluded from the site; `docs/agents/` and `docs/superpowers/` are working notes and also excluded. If you add a Markdown file under `docs/`, either add it to `nav` in `mkdocs.yml` or to `exclude_docs` — do not leave it unlisted.
- Documentation in this repository is written in plain, concrete prose; avoid marketing filler and AI clichés. Keep code examples runnable and paths accurate.
- `scripts/docs-drift.py` checks docs claims against code; run it after editing config/feature docs.
- Existing authoritative docs: `docs/configuration.md`, `docs/config-reference.md`, `docs/config-conventions.md`, `docs/ipc.md`, `docs/widgets.md`, plus design docs (`hdr-design.md`, `1.0-readiness.md`, etc.). Prefer linking to them rather than duplicating them in new files.

## Config Reference and Example Config

- `mandir/src/config.example.conf` must pass `mctl check-config --strict`; keep it valid whenever parser/validator semantics change.
- `mandir-config/src/stock-settings.conf` and `stock-binds.conf` are the source of compiled defaults. `mandir/assets/default-config.conf` / `default-binds.conf` mirror them as fully commented files (every line prefixed by `# `). Update both sides together.
- Config conventions (key naming, section layout, comment style) are documented in `docs/config-conventions.md`; follow them for new options. Parser options are validated by the unknown-option diagnostics in `mandir-config/src/parser/rules.rs` and `validator.rs` — add any new key to the appropriate key list there.
- `mctl` action docs, the man pages under `man/`, and shell completions under `contrib/completions/` are generated from the action catalogue; do not hand-edit generated copies, regenerate and verify with `./contrib/completions/generate.sh --check` and the action-docs test (see `testing-and-gates.md`).

## Shell and User-Facing Defaults

- User config in `~/.config/mandir/config.conf` is generated/merged from `default-config.conf` plus fragments. Don't write imperative changes into a live user config as part of a code fix; change the stock/compiled defaults and the shipped mirror instead.
- Never modify the wallpaper (`wallpaper_dir` or the wallpaper file) unless explicitly requested; tests and builds must leave the user's wallpaper untouched.
- Docs for bar widgets/profiles (`mshell/examples/profiles/*.yaml`) must match `mshell-crates/mshell-config/src/schema/config/bars.rs` and `bar_widgets.rs` defaults.

## Commit and Review Hygiene

- Keep changes scoped: one feature/fix per commit. Conventional-commit subjects; body explains why and what alternative was rejected.
- Leave unrelated modified files (e.g. other sessions' scratchpad work) uncommitted unless they belong to the task.
- Do not commit `.opencode/state/`, `.opencode/cache/`, `.opencode/todo/`, `target/`, screenshots (`*.png` outside tracked assets), or `graphify-out/`.
