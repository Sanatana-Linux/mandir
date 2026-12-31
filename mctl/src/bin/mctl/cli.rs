//! The clap command line: `Args`, the `Command` subcommand tree and its
//! nested action enums.

use clap::{Parser, Subcommand};
use clap_complete::Shell;

// ── CLI ───────────────────────────────────────────────────────────────────────

#[derive(Parser, Debug)]
#[command(
    name = "mctl",
    version,
    about = "mandir compositor control",
    long_about = "Query and control the mandir Wayland compositor over its Unix-socket IPC.\n\
                  \n\
                  EXAMPLES:\n  \
                    mctl doctor                         # one-shot health check (config, socket, GPU, services)\n  \
                    mctl status                         # current focused-client / workspace state\n  \
                    mctl watch                          # stream state updates (Ctrl-C to stop)\n  \
                    mctl workspace 128                 # switch both monitors to workspace 8\n  \
                    mctl layout 1                       # switch to layout #1 (scroller)\n  \
                    mctl dispatch togglefloating        # toggle focused window's float state\n  \
                    mctl dispatch workspace_view 4      # switch both monitors to workspace 3\n  \
                    mctl dispatch spawn 'kitty -e htop' # run shell command\n  \
                    mctl actions                        # list every dispatch action\n  \
                    mctl completions bash               # emit bash completion script\n  \
                  \n\
                  Bind-line equivalent in `~/.config/mandir/config.conf`:\n  \
                    bind = super+ctrl,Escape,unscratchpad\n  \
                    bind = super,Return,spawn,kitty\n  \
                    bind = super,1,workspace_view,1\n  \
                  \n\
                   Workspace N corresponds to `1 << (N - 1)`. Exactly one workspace is active globally; \
                   both monitors show it, and a window belongs to one workspace.\n  \
                   Use `mctl actions --group Workspace` for the workspace action reference."
)]
pub(super) struct Args {
    /// Output to target (default: focused, falls back to first)
    #[arg(short, long)]
    pub(super) output: Option<String>,

    #[command(subcommand)]
    pub(super) command: Command,
}

#[derive(Subcommand, Debug)]
pub(super) enum Command {
    /// Dispatch a compositor command by name (mandir's internal dispatch table)
    #[command(
        alias = "d",
        display_order = 20,
        long_about = "Dispatch a compositor command by name.\n\
                      \n\
                      The action <NAME> is the same string used in `bind = MODS,KEY,<NAME>,<args>` \
                      lines in `config.conf`. Up to 5 trailing args fill the dispatch slots:\n\
                      \n  \
                        ARGS[0] → slot 1 → arg.i   (i32, parsed; empty / non-numeric ⇒ 0)\n  \
                        ARGS[1] → slot 2 → arg.i2  (i32, parsed; rarely used)\n  \
                        ARGS[2] → slot 3 → arg.f   (f32, parsed; empty / non-numeric ⇒ 0.0)\n  \
                        ARGS[3] → slot 4 → arg.v   (string; primary string payload)\n  \
                        ARGS[4] → slot 5 → arg.v2  (string; secondary)\n\
                      \n  \
                      String-taking actions (`spawn`, `theme`, `run_script`, scratchpad commands) \
                      read from slot 4, so the string goes in position 3 (with slots 1-3 left empty). \
                      See `mandir_config::Arg` doc comment for the full wire-↔-field table.\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl dispatch killclient                       # close focused window\n  \
                        mctl dispatch togglefullscreen\n  \
                        mctl dispatch focusdir right                   # focus next window to the right\n  \
                         mctl dispatch workspace_view 128               # arg.i = 128 → workspace 8\n  \
                         mctl dispatch move_to_workspace_and_view 4      # move to workspace 3 + follow\n  \
                        mctl dispatch setlayout 2                      # arg.i = 2 (layout index)\n  \
                        mctl dispatch movewin 40 0                     # arg.i = 40, arg.i2 = 0\n  \
                        mctl dispatch spawn '' '' '' 'firefox …'       # string in slot 4 (arg.v)\n  \
                        mctl dispatch theme '' '' '' default           # preset name in slot 4\n  \
                      \n\
                      Run `mctl actions --verbose` for per-action arg shapes."
    )]
    Dispatch {
        /// Dispatch action name (e.g. `view`, `togglefloating`, `setlayout`, `killclient`).
        /// `mctl actions` prints every accepted name.
        name: String,
        /// Up to 5 positional arguments → dispatch slots 1-5 in order.
        /// See the long help (`mctl dispatch --help`) for the slot ↔
        /// field mapping; the common pitfall is putting a string in
        /// slot 1 (numeric) instead of slot 4 (string).
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },

    /// File-logging controls (~/.local/state/mandir/logs/mandir-*.log).
    #[command(long_about = "Control mandir's file logging. Logs live flat in \
                      ~/.local/state/mandir/logs as mandir-YYYYMMDD-HHMMSS.log \
                      (last `log_keep_sessions` kept; a mandir-latest.log \
                      symlink points at the current one).\n\
                      \n\
                      `level`/`enable`/`disable` retune the *running* \
                      compositor live (no restart); they map to the \
                      `loglevel` / `logenabled` dispatch actions. `path` and \
                      `open` are local conveniences.\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl log level debug    # go deep, live\n  \
                        mctl log level info     # back to normal\n  \
                        mctl log path           # print the log dir + current file\n  \
                        mctl log open           # open the log dir")]
    Log {
        #[command(subcommand)]
        action: LogCmd,
    },

    /// List / enable / disable plugins (~/.config/mandir/plugins/<name>/).
    #[command(long_about = "Inspect and toggle plugins discovered under \
                      ~/.config/mandir/plugins/<name>/plugin.toml. `list` shows each \
                      plugin's name / version / enabled flag (on-disk state). \
                      `enable` / `disable` flip the manifest's `enabled` key; the \
                      change takes effect on the next mandir start (plugins load once \
                      at startup, so there is no live toggle).\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl plugin list\n  \
                        mctl plugin disable my-plugin\n  \
                        mctl plugin enable my-plugin")]
    Plugin {
        #[command(subcommand)]
        action: PluginCmd,
    },

    /// One-shot Rhai script execution against the live compositor (W3.2).
    #[command(
        display_order = 22,
        long_about = "Evaluate a Rhai script once against the live mandir \
                      session. Same binding surface + sandbox as \
                      ~/.config/mandir/init.rhai; works whether or not \
                      init.rhai exists. Hook registrations inside the \
                      script (on_focus_change(...) etc.) persist after \
                      the run.\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl run /tmp/test.rhai      # ad-hoc test\n  \
                        mctl run plugin.rhai         # register a hook live"
    )]
    Run {
        /// Path to the Rhai script file. Resolved relative to the
        /// caller's CWD (mctl client side); the absolute path is
        /// what gets sent to the compositor.
        file: std::path::PathBuf,
    },

    /// Translate a Hyprland or Sway/i3 config to mandir (W4.4).
    #[command(
        display_order = 23,
        long_about = "Translate a Hyprland or Sway/i3 config file to a mandir \
                      `config.conf`. Reads <FILE>, emits the translated config \
                      to stdout (or `-o OUT`). Only keybinds + spawn lines are \
                      auto-translated; window rules / animations / monitor \
                      topology need manual re-authoring (`config.example.conf` \
                      walks every section).\n\
                      \n\
                      Format is auto-detected from the file path or first 200 \
                      lines (`bind = ...` → hyprland, `bindsym ...` → sway). \
                      Override with `--from hyprland|sway`.\n\
                      \n\
                      Niri's KDL config is intentionally out-of-scope: niri's \
                       workspaces+scrolling model doesn't map cleanly onto \
                       mandir's fixed exclusive-workspace model — auto-translating it would \
                      invent semantics niri users wouldn't expect.\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl migrate ~/.config/hypr/hyprland.conf > ~/.config/mandir/config.conf\n  \
                        mctl migrate --from sway ~/.config/sway/config -o /tmp/mandir.conf\n  \
                        mctl check-config /tmp/mandir.conf  # validate the result"
    )]
    Migrate {
        /// Source config file.
        file: std::path::PathBuf,
        /// Force a specific source format (otherwise auto-detected).
        #[arg(long, value_name = "FORMAT")]
        from: Option<String>,
        /// Write output to a file instead of stdout.
        #[arg(short, long, value_name = "PATH")]
        output: Option<std::path::PathBuf>,
    },

    /// Select one workspace globally (bitmask-compatible syntax)
    #[command(
        name = "workspace",
        alias = "tags",
        display_order = 21,
        long_about = "Select one workspace globally. Both monitors show the same selection; each window has one home workspace.\n\
                      \n\
                      Workspace N is encoded as `1 << (N - 1)` for compatibility with the IPC protocol. \
                      A multi-bit mask is normalized to one workspace; it never creates a union view.\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl workspace 1            # show workspace 1 on both monitors\n  \
                        mctl workspace 128          # show workspace 8 on both monitors\n  \
                        mctl workspace 5            # normalize to workspace 1; not a union view\n  \
                        mctl -o eDP-1 workspace 64  # select workspace 7 using eDP-1 history"
    )]
    Workspace {
        /// Workspace mask. Workspace N → `1 << (N - 1)`.
        mask: u32,
        /// 1 = write the workspace into every monitor's previous-workspace slot.
        #[arg(default_value = "0")]
        toggle: u32,
    },

    /// Mutate the focused client's workspace assignment (advanced)
    #[command(
        name = "client-workspace",
        alias = "client-tags",
        display_order = 23,
        long_about = "Mutate the focused client's workspace assignment.\n\
                      \n\
                      Applies `(workspace & AND_MASK) ^ XOR_MASK`; the compositor normalizes the result to one workspace. \
                      Prefer `mctl dispatch move_to_workspace <MASK>` for normal use."
    )]
    ClientWorkspace {
        /// Bitmask AND'd with the client's current workspace.
        and_mask: u32,
        /// Bitmask XOR'd with the result.
        xor_mask: u32,
    },

    /// Set layout by index (0-based, matches the compositor's layout list)
    #[command(
        display_order = 22,
        long_about = "Set the focused monitor's current workspace layout by 0-based index.\n\
                      \n\
                      The index ordering matches the list announced by the compositor at \
                      registry-bind time — see the `layouts:` line in `mctl status`. \
                      Prefer `mctl dispatch setlayout <name>` for stability across config \
                      changes (the index moves when the layout list reorders)."
    )]
    Layout {
        /// 0-based layout index.
        index: u32,
    },

    /// Quit the compositor cleanly
    #[command(display_order = 31)]
    Quit,

    /// Reload `~/.config/mandir/config.conf`
    ///
    /// By default runs `check-config` first and refuses to reload when
    /// the file has errors; mandir checks again and keeps the running
    /// config too. `--force` applies it anyway.
    #[command(display_order = 30)]
    Reload {
        /// Apply the config even when it has errors: skip mctl's pre-check
        /// and ask mandir to load what it can. mandir still refuses a file
        /// it can't read, keeps the error banner up, and doesn't save the
        /// config as the last-good generation (the boot fallback).
        #[arg(long)]
        force: bool,
    },

    /// Live-swap the visual theme preset
    ///
    /// Built-ins: `default`, `minimal`, `gaudy`. The first preset
    /// switch captures a baseline of the on-disk theme values;
    /// `theme default` restores them. `mctl reload` invalidates
    /// the baseline so reload + `default` lands the freshly-parsed
    /// values.
    #[command(display_order = 32)]
    Theme {
        /// Preset name: `default`, `minimal`, or `gaudy`.
        preset: String,
    },

    /// Save global workspace and per-monitor layout state to session.json
    ///
    /// Writes to `$XDG_STATE_HOME/mandir/session.json` (defaults to
    /// `~/.local/state/mandir/session.json`). Captures every
    /// global workspace selection, per-monitor workspace history/layout/mfact/nmaster, and
    /// currently-parked scratchpad entries. Open windows are not
    /// captured — clients are bound to processes, the spawn line
    /// lives in user-space.
    #[command(name = "session-save", display_order = 33, alias = "session_save")]
    SessionSave,

    /// Restore global workspace and per-monitor layout state from session.json
    ///
    /// Matches monitors by output name; entries for absent
    /// monitors get logged + skipped. Scratchpad presence is
    /// re-flagged on live clients matching by `app_id`.
    #[command(name = "session-load", display_order = 34, alias = "session_load")]
    SessionLoad,

    /// Raw IPC query — print one JSON reply and exit.
    #[command(
        display_order = 2,
        long_about = "Send a `get <topic> [args…]` request over mandir's IPC socket and \
                      pretty-print the single JSON reply.\n\n\
                      TOPICS: state | clients | client <id> | monitors | monitor <name> | \
                       workspace <monitor> | tags <monitor> (legacy) | focused | layouts | keyboard-layout | \
                      config-errors | layers\n\n\
                      EXAMPLES:\n  \
                        mctl get state\n  \
                        mctl get clients\n  \
                         mctl get workspace DP-3"
    )]
    Get {
        /// Topic and any args (e.g. `state`, `client 3`, `workspace DP-3`).
        #[arg(required = true, num_args = 1..)]
        topic: Vec<String>,
    },

    /// Stream state updates from mandir (runs until Ctrl-C)
    #[command(
        display_order = 2,
        long_about = "Subscribe to a `watch <topic>` stream over mandir's IPC socket and \
                      print a fresh JSON frame on every change. With no topic this watches \
                      `state` (the full snapshot) and renders the human status block; with \
                      a topic it prints raw JSON frames.\n\n\
                      EXAMPLES:\n  \
                        mctl watch                 # live status (state)\n  \
                         mctl watch workspace DP-3  # workspace frame for one monitor\n  \
                        mctl watch focused"
    )]
    Watch {
        /// Topic to watch (omit for `state` + human status rendering).
        #[arg(num_args = 0..)]
        topic: Vec<String>,
    },

    /// Print current status (one shot)
    #[command(
        display_order = 1,
        long_about = "Print the focused output's current state once and exit.\n\
                      \n\
                       Default output is the human-readable `output= … workspace[N] …` block.\n\
                      `--json` emits a machine-readable JSON document with every output, \
                       every workspace, the announced layout list and the per-output focused-client \
                      details — designed for status-bar widgets and `jq` pipelines that don't \
                      want to scrape the text format.\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl status                    # human-readable\n  \
                        mctl status --json             # full state as JSON\n  \
                        mctl status --json | jq '.outputs[] | select(.active) | .focused.appid'"
    )]
    Status {
        /// Emit JSON instead of the default `output=… workspace[N]=…` text
        /// format. Schema is stable: `{ outputs: [{ name, active,
        /// layout, layout_idx, focused: { appid, title, fullscreen,
        /// floating, x, y, width, height }, workspaces: [{ index, state,
        /// clients, focused }] }], layouts: [..] }`.
        #[arg(long)]
        json: bool,
    },

    /// List every dispatch action mandir accepts (for binds and `mctl dispatch`)
    #[command(
        display_order = 40,
        long_about = "Print every dispatch action mandir accepts, grouped by purpose, with \
                      argument-shape hints. Use `--verbose` for inline detail / examples, \
                      `--group <name>` to filter to a single section, `--names` for a flat \
                      newline-separated list (drives shell completion).\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl actions                       # full grouped list\n  \
                        mctl actions --verbose             # with detail / examples\n  \
                        mctl actions --group Scratchpad    # one section\n  \
                        mctl actions --names               # newline list, completion-friendly"
    )]
    Actions {
        /// Print the optional `detail` block under each action.
        #[arg(short, long)]
        verbose: bool,
        /// Filter to a single group (Workspace, Focus, Layout, Scroller, Window, Scratchpad, Overview, System).
        #[arg(short, long)]
        group: Option<String>,
        /// Flat newline list of every accepted spelling (canonical + aliases).
        #[arg(long, conflicts_with_all = ["verbose", "group"])]
        names: bool,
    },

    /// Mirror one output onto another (presentation mode)
    ///
    /// Shows SOURCE's picture on TARGET, scaled to fit and letterboxed.
    /// TARGET leaves the layout (its windows move to another output and
    /// the pointer can't enter it) until `mctl mirror stop` or either
    /// output unplugs. Without names: the laptop panel onto the first
    /// external output.
    ///
    ///   mctl mirror start                 # eDP-1 → first external
    ///   mctl mirror start eDP-1 DP-3
    ///   mctl mirror toggle
    ///   mctl mirror stop
    ///   mctl mirror status [--json]
    #[command(display_order = 38)]
    Mirror {
        #[command(subcommand)]
        action: MirrorCmd,
    },

    /// Config generation history — list, diff, or roll back
    /// `~/.config/mandir/config.conf`
    ///
    /// A copy of config.conf is saved every time it successfully takes
    /// effect (compositor boot, or a successful `mctl reload`). `list`
    /// shows the saved history, `diff` compares one against the live
    /// file, `rollback` restores one and reloads.
    #[command(display_order = 43)]
    Config {
        #[command(subcommand)]
        action: ConfigCmd,
    },

    /// Show the running compositor's config diagnostics (niri-style)
    ///
    /// Hyprland's `hyprctl configerrors` analogue: what mandir's config
    /// check found at startup, then after each reload. Empty when the
    /// config is clean. Reads from the live compositor (via
    /// the same state snapshot IPC `mctl status` uses), so it reflects
    /// what the compositor actually applied — not what
    /// `check-config` thinks about the file on disk right now.
    #[command(display_order = 38)]
    ConfigErrors,

    /// Validate the user's config (niri-style diagnostics)
    ///
    /// Catches unknown keys, regex errors, duplicate binds, missing
    /// source files, lone-mango leftovers. `--help` prints the full
    /// rule list + exit-code semantics.
    #[command(
        long_about = "Sanity-check a mandir config file without launching the compositor.\n\
                      \n\
                      Catches:\n  \
                        * Unknown top-level keys (not in the documented schema).\n  \
                        * Unknown windowrule / layerrule / monitorrule / workspacerule fields.\n  \
                        * Invalid regex patterns in `appid:`, `title:`, `exclude_*:`, `layer_name:` slots.\n  \
                        * Duplicate `bind = MODS,KEY,…` lines in the same keymode (the first one wins).\n  \
                        * Unresolvable `source = …` / `include = …` includes.\n  \
                        * Lone-mango option carry-overs that mandir doesn't yet implement (warning).\n  \
                      \n\
                      Exits 0 on a clean parse, 1 on errors (or on any warning with --strict), \
                      2 if the file itself can't be read.\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl check-config\n  \
                        mctl check-config --config ~/dotfiles/mandir/config.conf\n  \
                        mctl check-config --strict      # CI: warnings fail too\n  \
                        mctl check-config 2>&1 | grep ERROR"
    )]
    #[command(display_order = 42)]
    CheckConfig {
        /// Path to inspect. Defaults to `~/.config/mandir/config.conf`.
        #[arg(long)]
        config: Option<std::path::PathBuf>,
        /// Treat warnings as errors: exit 1 when there is any diagnostic
        /// (for CI and pre-commit checks of a config).
        #[arg(long)]
        strict: bool,
    },

    /// Dry-run windowrules against an app_id / title pair
    ///
    /// Pure config introspection — doesn't query the running
    /// compositor. Useful for sanity-checking `windowrule` patterns
    /// without launching the app.
    #[command(
        long_about = "Walk `~/.config/mandir/config.conf` (or the file passed via \
                      `--config`) and print the windowrules that match a given \
                      app_id / title.\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl rules --appid Spotify\n  \
                        mctl rules --appid Kenp --title 'Helium'\n  \
                        mctl rules --config ~/work/test.conf --appid clipse\n  \
                      \n\
                      Output groups matching rules first (with the fields each rule \
                      sets), then non-matching rules with the reason they were \
                      rejected (positive pattern miss / exclude pattern hit).\n\
                      \n\
                      Useful when a rule isn't firing — pinpoints the regex problem \
                      without needing to launch the app and watch journalctl."
    )]
    #[command(display_order = 41)]
    Rules {
        /// Path to the config to inspect. Defaults to
        /// `$XDG_CONFIG_HOME/mandir/config.conf`, falling back to
        /// `~/.config/mandir/config.conf`.
        #[arg(long)]
        config: Option<std::path::PathBuf>,
        /// app_id pattern to test rules against.
        #[arg(long, default_value = "")]
        appid: String,
        /// Window title to test against. Empty = match-anything.
        #[arg(long, default_value = "")]
        title: String,
        /// Show non-matching rules too, with the reason they didn't fire.
        #[arg(short, long)]
        verbose: bool,
    },

    /// Generate a shell-completion script (bash / zsh / fish / elvish / powershell)
    #[command(
        long_about = "Emit a shell-completion script to stdout for the requested shell.\n\
                      \n\
                      INSTALL:\n  \
                        bash:  mctl completions bash > ~/.local/share/bash-completion/completions/mctl\n  \
                        zsh:   mctl completions zsh  > ~/.local/share/zsh/site-functions/_mctl\n  \
                        fish:  mctl completions fish > ~/.config/fish/completions/mctl.fish\n  \
                      \n\
                      The same output is checked in under `contrib/completions/` (regenerated \
                      by `just completions`) and installed system-wide by the package. These are \
                      static completions — `mctl dispatch <NAME>` is free text; list the actions \
                      with `mctl actions --names`."
    )]
    #[command(display_order = 43)]
    Completions {
        /// Shell to generate for.
        #[arg(value_enum)]
        shell: Shell,
    },

    /// Health check — config, socket, version sync, GPU, services in one pass.
    #[command(
        display_order = 2,
        long_about = "Run a one-shot health check over a mandir install and print a \
                      ✓ / ⚠ / ✗ line per check, then a summary.\n\
                      \n\
                      Unifies the scattered diagnostics — config validation \
                      (`check-config`), the running compositor's rejected lines \
                      (`config-errors`), socket reachability, mandir↔mctl version \
                      sync (catches 'installed a new mandir but haven't re-logged \
                      in'), GPU render nodes, matugen, and the mshell / portal \
                      D-Bus services.\n\
                      \n\
                      Exits non-zero if any check is an outright error, so it \
                      works as a scriptable smoke test. Optional pieces (matugen, \
                      busctl) degrade to warnings, never failures."
    )]
    Doctor,

    /// List every open window with workspace, monitor, app_id, title.
    ///
    /// Reads `the mandir IPC socket` (mandir refreshes
    /// it on every arrange/focus/output-change event). Same data
    /// you'd get from triggering `pkill -USR1 mandir` and grepping
    /// the journal, but live and parseable.
    #[command(
        alias = "client",
        display_order = 3,
        long_about = "List every open window the compositor knows about — workspace, \
                      monitor, app_id, title, geometry, focus, floating/fullscreen \
                      state. Reads the compositor state snapshot over the IPC socket which mandir \
                      refreshes on every relevant event.\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl clients                        # all windows, table\n  \
                        mctl clients --json                 # full JSON\n  \
                         mctl clients --workspace 2           # only workspace 2 windows\n  \
                        mctl clients --monitor DP-3         # only DP-3 windows\n  \
                        mctl clients --app-id helium        # match app_id substring\n  \
                        mctl clients --json | jq '.[] | .app_id'\n  \
                      \n\
                       Output columns: WORKSPACE  MON  APP-ID  TITLE  (+ markers for \
                      focused/floating/fullscreen). Pass `--wide` for the \
                      full geometry column."
    )]
    Clients {
        /// JSON dump of the full client list.
        #[arg(long)]
        json: bool,
        /// Filter by workspace number (1-based; `--tag` is a compatibility alias).
        #[arg(long, visible_alias = "tag")]
        workspace: Option<u32>,
        /// Filter by monitor connector name (e.g. `--monitor DP-3`).
        #[arg(long)]
        monitor: Option<String>,
        /// Filter by app_id substring (case-insensitive).
        #[arg(long)]
        app_id: Option<String>,
        /// Include the geometry column (`x,y wxh`).
        #[arg(long)]
        wide: bool,
    },

    /// List every connected output with mode, position, scale, layout.
    #[command(
        alias = "monitors",
        display_order = 4,
        long_about = "List every connected output: connector name, position in \
                      the global compositor coordinate space, mode, scale, \
                       transform, current layout, active workspace. Reads the \
                      same state file as `mctl clients`.\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl outputs\n  \
                        mctl outputs --json\n  \
                        mctl outputs --json | jq '.[].name'\n  \
                        mctl outputs --scales\n\
                      \n\
                      --scales lists, per output, the scales from 0.5 to 4 at \
                      which its mode has a whole-pixel logical size and that \
                      fractional-scale clients get exactly (whole 120ths); \
                      `--json` always carries them as `available_scales`."
    )]
    Outputs {
        #[arg(long)]
        json: bool,
        /// Also list the scales each output can use without blurring.
        #[arg(long)]
        scales: bool,
    },

    /// Per-output frame counters: renders, empties, empty ratio, queue errors.
    #[command(
        display_order = 5,
        long_about = "Per-output render performance, read live from the \
                      compositor (the `perf` IPC topic — kept out of the hot \
                      state stream). The table shows the last-60s rolling window: \
                      windowed frame rate (1s + 60s), the recent empty (no-damage) \
                      ratio, the render-latency tail (p50/p95/p99 ms) — where \
                      jank hides that a mean would average away — the direct-\
                      scanout share of presented frames (SCAN%: fullscreen \
                      video on the primary plane, zero composite cost), and \
                      the composited damage area (DMG p50/p95, megapixels per \
                      frame; large values mean full-screen redraws). \
                      A high empty ratio is healthy (the compositor skipping \
                      redundant work); rising queue errors point at a flaky \
                      modeset/plane. `--json` also carries the lifetime totals \
                      (renders / queued / empties) and every window (fps_1s / \
                      fps_10s / fps_60s).\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl perf                       # one-shot table\n  \
                        mctl perf --watch               # live, refreshes every 1s\n  \
                        mctl perf --json | jq '.outputs[] | {name, fps_60s, render_us_p99}'"
    )]
    Perf {
        #[arg(long)]
        json: bool,
        /// Refresh the table once a second until interrupted (ignored with --json).
        #[arg(long)]
        watch: bool,
    },

    /// Print the focused window's app_id + title (terse, scriptable).
    #[command(
        alias = "active",
        display_order = 6,
        long_about = "Print the focused window's app_id + title in a single \
                      line — designed for status-bar scripts that just need \
                      `who has focus right now`. `--json` for the full \
                      client object.\n\
                      \n\
                      EXAMPLES:\n  \
                        mctl focused                    # `app_id · title`\n  \
                        mctl focused --json | jq .title"
    )]
    Focused {
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand, Debug)]
pub(super) enum LogCmd {
    /// Set the file-log level live: error | warn | info | debug | trace.
    Level {
        /// One of error, warn, info, debug, trace.
        level: String,
    },
    /// Turn file logging on, live.
    Enable,
    /// Turn file logging off, live.
    Disable,
    /// Print the log directory and the current-session file path.
    Path,
    /// Open the log directory in the default file manager.
    Open,
}

#[derive(Subcommand, Debug)]
pub(super) enum PluginCmd {
    /// List discovered plugins + their enabled state (on-disk).
    List,
    /// Enable a plugin by name (takes effect on the next mandir start).
    Enable {
        /// Plugin directory name or manifest `name`.
        name: String,
    },
    /// Disable a plugin by name (takes effect on the next mandir start).
    Disable {
        /// Plugin directory name or manifest `name`.
        name: String,
    },
}

#[derive(Subcommand, Debug)]
pub(super) enum ConfigCmd {
    /// List saved config.conf generations, newest first (index 0 = most recent).
    List {
        /// Path to the live config to compare each generation against.
        /// Defaults to `~/.config/mandir/config.conf`.
        #[arg(long)]
        config: Option<std::path::PathBuf>,
    },
    /// Show a unified diff between a saved generation and the live file.
    Diff {
        /// Generation index (0 = most recent). Default: 0.
        n: Option<usize>,
        /// Path to the live config. Defaults to `~/.config/mandir/config.conf`.
        #[arg(long)]
        config: Option<std::path::PathBuf>,
    },
    /// Restore a saved generation to config.conf and reload.
    Rollback {
        /// Generation index (0 = most recent). Default: index 0 (the
        /// last known-good) if the live file has unsaved changes
        /// (e.g. after a failed reload), else 1 (one before the
        /// current file).
        n: Option<usize>,
        /// Skip the symlink/overwrite confirmation prompt.
        #[arg(long)]
        yes: bool,
        /// Path to the live config. Defaults to `~/.config/mandir/config.conf`.
        #[arg(long)]
        config: Option<std::path::PathBuf>,
    },
}

#[derive(Subcommand, Debug)]
pub(super) enum MirrorCmd {
    /// Start mirroring SOURCE onto TARGET (defaults: laptop → external).
    Start {
        source: Option<String>,
        target: Option<String>,
    },
    /// Stop mirroring if active, else start like `start`.
    Toggle {
        source: Option<String>,
        target: Option<String>,
    },
    /// Stop mirroring; the target returns to the layout.
    Stop,
    /// Print the running mirror (`--json`: the `mirror` IPC object).
    Status {
        #[arg(long)]
        json: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_list_parses() {
        let args = Args::try_parse_from(["mctl", "config", "list"]).unwrap();
        let Command::Config {
            action: ConfigCmd::List { config },
        } = args.command
        else {
            panic!("expected ConfigCmd::List");
        };
        assert_eq!(config, None);
    }

    #[test]
    fn config_list_accepts_config_override() {
        let args =
            Args::try_parse_from(["mctl", "config", "list", "--config", "/tmp/x.conf"]).unwrap();
        let Command::Config {
            action: ConfigCmd::List { config },
        } = args.command
        else {
            panic!("expected ConfigCmd::List");
        };
        assert_eq!(config, Some(std::path::PathBuf::from("/tmp/x.conf")));
    }

    #[test]
    fn config_diff_defaults_n_to_none() {
        let args = Args::try_parse_from(["mctl", "config", "diff"]).unwrap();
        let Command::Config {
            action: ConfigCmd::Diff { n, config },
        } = args.command
        else {
            panic!("expected ConfigCmd::Diff");
        };
        assert_eq!(n, None);
        assert_eq!(config, None);
    }

    #[test]
    fn config_diff_accepts_explicit_n() {
        let args = Args::try_parse_from(["mctl", "config", "diff", "2"]).unwrap();
        let Command::Config {
            action: ConfigCmd::Diff { n, config },
        } = args.command
        else {
            panic!("expected ConfigCmd::Diff");
        };
        assert_eq!(n, Some(2));
        assert_eq!(config, None);
    }

    #[test]
    fn config_diff_accepts_config_override() {
        let args = Args::try_parse_from(["mctl", "config", "diff", "2", "--config", "/tmp/x.conf"])
            .unwrap();
        let Command::Config {
            action: ConfigCmd::Diff { n, config },
        } = args.command
        else {
            panic!("expected ConfigCmd::Diff");
        };
        assert_eq!(n, Some(2));
        assert_eq!(config, Some(std::path::PathBuf::from("/tmp/x.conf")));
    }

    #[test]
    fn config_rollback_defaults_n_and_yes() {
        let args = Args::try_parse_from(["mctl", "config", "rollback"]).unwrap();
        let Command::Config {
            action: ConfigCmd::Rollback { n, yes, config },
        } = args.command
        else {
            panic!("expected ConfigCmd::Rollback");
        };
        assert_eq!(n, None);
        assert!(!yes);
        assert_eq!(config, None);
    }

    #[test]
    fn config_rollback_accepts_n_and_yes_flag() {
        let args = Args::try_parse_from(["mctl", "config", "rollback", "3", "--yes"]).unwrap();
        let Command::Config {
            action: ConfigCmd::Rollback { n, yes, config },
        } = args.command
        else {
            panic!("expected ConfigCmd::Rollback");
        };
        assert_eq!(n, Some(3));
        assert!(yes);
        assert_eq!(config, None);
    }

    #[test]
    fn config_rollback_accepts_config_override() {
        let args = Args::try_parse_from([
            "mctl",
            "config",
            "rollback",
            "--yes",
            "--config",
            "/tmp/x.conf",
        ])
        .unwrap();
        let Command::Config {
            action: ConfigCmd::Rollback { n, yes, config },
        } = args.command
        else {
            panic!("expected ConfigCmd::Rollback");
        };
        assert_eq!(n, None);
        assert!(yes);
        assert_eq!(config, Some(std::path::PathBuf::from("/tmp/x.conf")));
    }

    #[test]
    fn mirror_args_parse() {
        use super::MirrorCmd;
        let args = Args::try_parse_from(["mctl", "mirror", "start", "eDP-1", "DP-3"]).unwrap();
        let Command::Mirror {
            action: MirrorCmd::Start { source, target },
        } = args.command
        else {
            panic!("expected mirror start");
        };
        assert_eq!(
            (source.as_deref(), target.as_deref()),
            (Some("eDP-1"), Some("DP-3"))
        );
        assert!(Args::try_parse_from(["mctl", "mirror", "stop"]).is_ok());
        assert!(Args::try_parse_from(["mctl", "mirror", "status", "--json"]).is_ok());
    }
}
