# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_mctl_global_optspecs
	string join \n o/output= h/help V/version
end

function __fish_mctl_needs_command
	# Figure out if the current invocation already has a command.
	set -l cmd (commandline -opc)
	set -e cmd[1]
	argparse -s (__fish_mctl_global_optspecs) -- $cmd 2>/dev/null
	or return
	if set -q argv[1]
		# Also print the command, so this can be used to figure out what it is.
		echo $argv[1]
		return 1
	end
	return 0
end

function __fish_mctl_using_subcommand
	set -l cmd (__fish_mctl_needs_command)
	test -z "$cmd"
	and return 1
	contains -- $cmd[1] $argv
end

complete -c mctl -n "__fish_mctl_needs_command" -s o -l output -d 'Output to target (default: focused, falls back to first)' -r
complete -c mctl -n "__fish_mctl_needs_command" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_needs_command" -s V -l version -d 'Print version'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "dispatch" -d 'Dispatch a compositor command by name (mandir\'s internal dispatch table)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "log" -d 'File-logging controls (~/.local/state/mandir/logs/mandir-*.log)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "plugin" -d 'List / enable / disable plugins (~/.config/mandir/plugins/<name>/)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "run" -d 'One-shot Rhai script execution against the live compositor (W3.2)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "migrate" -d 'Translate a Hyprland or Sway/i3 config to mandir (W4.4)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "workspace" -d 'Select one workspace globally (bitmask-compatible syntax)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "client-workspace" -d 'Mutate the focused client\'s workspace assignment (advanced)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "layout" -d 'Set layout by index (0-based, matches the compositor\'s layout list)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "quit" -d 'Quit the compositor cleanly'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "reload" -d 'Reload `~/.config/mandir/config.conf`'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "theme" -d 'Live-swap the visual theme preset'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "session-save" -d 'Save global workspace and per-monitor layout state to session.json'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "session-load" -d 'Restore global workspace and per-monitor layout state from session.json'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "get" -d 'Raw IPC query — print one JSON reply and exit'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "watch" -d 'Stream state updates from mandir (runs until Ctrl-C)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "status" -d 'Print current status (one shot)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "actions" -d 'List every dispatch action mandir accepts (for binds and `mctl dispatch`)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "mirror" -d 'Mirror one output onto another (presentation mode)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "config" -d 'Config generation history — list, diff, or roll back `~/.config/mandir/config.conf`'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "config-errors" -d 'Show the running compositor\'s config diagnostics (niri-style)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "check-config" -d 'Validate the user\'s config (niri-style diagnostics)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "rules" -d 'Dry-run windowrules against an app_id / title pair'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "completions" -d 'Generate a shell-completion script (bash / zsh / fish / elvish / powershell)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "doctor" -d 'Health check — config, socket, version sync, GPU, services in one pass'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "clients" -d 'List every open window with workspace, monitor, app_id, title'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "outputs" -d 'List every connected output with mode, position, scale, layout'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "perf" -d 'Per-output frame counters: renders, empties, empty ratio, queue errors'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "focused" -d 'Print the focused window\'s app_id + title (terse, scriptable)'
complete -c mctl -n "__fish_mctl_needs_command" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mctl -n "__fish_mctl_using_subcommand dispatch" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand log; and not __fish_seen_subcommand_from level enable disable path open help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand log; and not __fish_seen_subcommand_from level enable disable path open help" -f -a "level" -d 'Set the file-log level live: error | warn | info | debug | trace'
complete -c mctl -n "__fish_mctl_using_subcommand log; and not __fish_seen_subcommand_from level enable disable path open help" -f -a "enable" -d 'Turn file logging on, live'
complete -c mctl -n "__fish_mctl_using_subcommand log; and not __fish_seen_subcommand_from level enable disable path open help" -f -a "disable" -d 'Turn file logging off, live'
complete -c mctl -n "__fish_mctl_using_subcommand log; and not __fish_seen_subcommand_from level enable disable path open help" -f -a "path" -d 'Print the log directory and the current-session file path'
complete -c mctl -n "__fish_mctl_using_subcommand log; and not __fish_seen_subcommand_from level enable disable path open help" -f -a "open" -d 'Open the log directory in the default file manager'
complete -c mctl -n "__fish_mctl_using_subcommand log; and not __fish_seen_subcommand_from level enable disable path open help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mctl -n "__fish_mctl_using_subcommand log; and __fish_seen_subcommand_from level" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand log; and __fish_seen_subcommand_from enable" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand log; and __fish_seen_subcommand_from disable" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand log; and __fish_seen_subcommand_from path" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand log; and __fish_seen_subcommand_from open" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand log; and __fish_seen_subcommand_from help" -f -a "level" -d 'Set the file-log level live: error | warn | info | debug | trace'
complete -c mctl -n "__fish_mctl_using_subcommand log; and __fish_seen_subcommand_from help" -f -a "enable" -d 'Turn file logging on, live'
complete -c mctl -n "__fish_mctl_using_subcommand log; and __fish_seen_subcommand_from help" -f -a "disable" -d 'Turn file logging off, live'
complete -c mctl -n "__fish_mctl_using_subcommand log; and __fish_seen_subcommand_from help" -f -a "path" -d 'Print the log directory and the current-session file path'
complete -c mctl -n "__fish_mctl_using_subcommand log; and __fish_seen_subcommand_from help" -f -a "open" -d 'Open the log directory in the default file manager'
complete -c mctl -n "__fish_mctl_using_subcommand log; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and not __fish_seen_subcommand_from list enable disable help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and not __fish_seen_subcommand_from list enable disable help" -f -a "list" -d 'List discovered plugins + their enabled state (on-disk)'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and not __fish_seen_subcommand_from list enable disable help" -f -a "enable" -d 'Enable a plugin by name (takes effect on the next mandir start)'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and not __fish_seen_subcommand_from list enable disable help" -f -a "disable" -d 'Disable a plugin by name (takes effect on the next mandir start)'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and not __fish_seen_subcommand_from list enable disable help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and __fish_seen_subcommand_from enable" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and __fish_seen_subcommand_from disable" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and __fish_seen_subcommand_from help" -f -a "list" -d 'List discovered plugins + their enabled state (on-disk)'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and __fish_seen_subcommand_from help" -f -a "enable" -d 'Enable a plugin by name (takes effect on the next mandir start)'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and __fish_seen_subcommand_from help" -f -a "disable" -d 'Disable a plugin by name (takes effect on the next mandir start)'
complete -c mctl -n "__fish_mctl_using_subcommand plugin; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mctl -n "__fish_mctl_using_subcommand run" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand migrate" -l from -d 'Force a specific source format (otherwise auto-detected)' -r
complete -c mctl -n "__fish_mctl_using_subcommand migrate" -s o -l output -d 'Write output to a file instead of stdout' -r -F
complete -c mctl -n "__fish_mctl_using_subcommand migrate" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand workspace" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand client-workspace" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand layout" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand quit" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand reload" -l force -d 'Apply the config even when it has errors: skip mctl\'s pre-check and ask mandir to load what it can. mandir still refuses a file it can\'t read, keeps the error banner up, and doesn\'t save the config as the last-good generation (the boot fallback)'
complete -c mctl -n "__fish_mctl_using_subcommand reload" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand theme" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand session-save" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand session-load" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand get" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand watch" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand status" -l json -d 'Emit JSON instead of the default `output=… workspace[N]=…` text format. Schema is stable: `{ outputs: [{ name, active, layout, layout_idx, focused: { appid, title, fullscreen, floating, x, y, width, height }, workspaces: [{ index, state, clients, focused }] }], layouts: [..] }`'
complete -c mctl -n "__fish_mctl_using_subcommand status" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand actions" -s g -l group -d 'Filter to a single group (Workspace, Focus, Layout, Scroller, Window, Scratchpad, Overview, System)' -r
complete -c mctl -n "__fish_mctl_using_subcommand actions" -s v -l verbose -d 'Print the optional `detail` block under each action'
complete -c mctl -n "__fish_mctl_using_subcommand actions" -l names -d 'Flat newline list of every accepted spelling (canonical + aliases)'
complete -c mctl -n "__fish_mctl_using_subcommand actions" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and not __fish_seen_subcommand_from start toggle stop status help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and not __fish_seen_subcommand_from start toggle stop status help" -f -a "start" -d 'Start mirroring SOURCE onto TARGET (defaults: laptop → external)'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and not __fish_seen_subcommand_from start toggle stop status help" -f -a "toggle" -d 'Stop mirroring if active, else start like `start`'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and not __fish_seen_subcommand_from start toggle stop status help" -f -a "stop" -d 'Stop mirroring; the target returns to the layout'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and not __fish_seen_subcommand_from start toggle stop status help" -f -a "status" -d 'Print the running mirror (`--json`: the `mirror` IPC object)'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and not __fish_seen_subcommand_from start toggle stop status help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and __fish_seen_subcommand_from start" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and __fish_seen_subcommand_from toggle" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and __fish_seen_subcommand_from stop" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and __fish_seen_subcommand_from status" -l json
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and __fish_seen_subcommand_from help" -f -a "start" -d 'Start mirroring SOURCE onto TARGET (defaults: laptop → external)'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and __fish_seen_subcommand_from help" -f -a "toggle" -d 'Stop mirroring if active, else start like `start`'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and __fish_seen_subcommand_from help" -f -a "stop" -d 'Stop mirroring; the target returns to the layout'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and __fish_seen_subcommand_from help" -f -a "status" -d 'Print the running mirror (`--json`: the `mirror` IPC object)'
complete -c mctl -n "__fish_mctl_using_subcommand mirror; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mctl -n "__fish_mctl_using_subcommand config; and not __fish_seen_subcommand_from list diff rollback help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand config; and not __fish_seen_subcommand_from list diff rollback help" -f -a "list" -d 'List saved config.conf generations, newest first (index 0 = most recent)'
complete -c mctl -n "__fish_mctl_using_subcommand config; and not __fish_seen_subcommand_from list diff rollback help" -f -a "diff" -d 'Show a unified diff between a saved generation and the live file'
complete -c mctl -n "__fish_mctl_using_subcommand config; and not __fish_seen_subcommand_from list diff rollback help" -f -a "rollback" -d 'Restore a saved generation to config.conf and reload'
complete -c mctl -n "__fish_mctl_using_subcommand config; and not __fish_seen_subcommand_from list diff rollback help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mctl -n "__fish_mctl_using_subcommand config; and __fish_seen_subcommand_from list" -l config -d 'Path to the live config to compare each generation against. Defaults to `~/.config/mandir/config.conf`' -r -F
complete -c mctl -n "__fish_mctl_using_subcommand config; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand config; and __fish_seen_subcommand_from diff" -l config -d 'Path to the live config. Defaults to `~/.config/mandir/config.conf`' -r -F
complete -c mctl -n "__fish_mctl_using_subcommand config; and __fish_seen_subcommand_from diff" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand config; and __fish_seen_subcommand_from rollback" -l config -d 'Path to the live config. Defaults to `~/.config/mandir/config.conf`' -r -F
complete -c mctl -n "__fish_mctl_using_subcommand config; and __fish_seen_subcommand_from rollback" -l yes -d 'Skip the symlink/overwrite confirmation prompt'
complete -c mctl -n "__fish_mctl_using_subcommand config; and __fish_seen_subcommand_from rollback" -s h -l help -d 'Print help'
complete -c mctl -n "__fish_mctl_using_subcommand config; and __fish_seen_subcommand_from help" -f -a "list" -d 'List saved config.conf generations, newest first (index 0 = most recent)'
complete -c mctl -n "__fish_mctl_using_subcommand config; and __fish_seen_subcommand_from help" -f -a "diff" -d 'Show a unified diff between a saved generation and the live file'
complete -c mctl -n "__fish_mctl_using_subcommand config; and __fish_seen_subcommand_from help" -f -a "rollback" -d 'Restore a saved generation to config.conf and reload'
complete -c mctl -n "__fish_mctl_using_subcommand config; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mctl -n "__fish_mctl_using_subcommand config-errors" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand check-config" -l config -d 'Path to inspect. Defaults to `~/.config/mandir/config.conf`' -r -F
complete -c mctl -n "__fish_mctl_using_subcommand check-config" -l strict -d 'Treat warnings as errors: exit 1 when there is any diagnostic (for CI and pre-commit checks of a config)'
complete -c mctl -n "__fish_mctl_using_subcommand check-config" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand rules" -l config -d 'Path to the config to inspect. Defaults to `$XDG_CONFIG_HOME/mandir/config.conf`, falling back to `~/.config/mandir/config.conf`' -r -F
complete -c mctl -n "__fish_mctl_using_subcommand rules" -l appid -d 'app_id pattern to test rules against' -r
complete -c mctl -n "__fish_mctl_using_subcommand rules" -l title -d 'Window title to test against. Empty = match-anything' -r
complete -c mctl -n "__fish_mctl_using_subcommand rules" -s v -l verbose -d 'Show non-matching rules too, with the reason they didn\'t fire'
complete -c mctl -n "__fish_mctl_using_subcommand rules" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand completions" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand doctor" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand clients" -l workspace -l tag -d 'Filter by workspace number (1-based; `--tag` is a compatibility alias)' -r
complete -c mctl -n "__fish_mctl_using_subcommand clients" -l monitor -d 'Filter by monitor connector name (e.g. `--monitor DP-3`)' -r
complete -c mctl -n "__fish_mctl_using_subcommand clients" -l app-id -d 'Filter by app_id substring (case-insensitive)' -r
complete -c mctl -n "__fish_mctl_using_subcommand clients" -l json -d 'JSON dump of the full client list'
complete -c mctl -n "__fish_mctl_using_subcommand clients" -l wide -d 'Include the geometry column (`x,y wxh`)'
complete -c mctl -n "__fish_mctl_using_subcommand clients" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand outputs" -l json
complete -c mctl -n "__fish_mctl_using_subcommand outputs" -l scales -d 'Also list the scales each output can use without blurring'
complete -c mctl -n "__fish_mctl_using_subcommand outputs" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand perf" -l json
complete -c mctl -n "__fish_mctl_using_subcommand perf" -l watch -d 'Refresh the table once a second until interrupted (ignored with --json)'
complete -c mctl -n "__fish_mctl_using_subcommand perf" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand focused" -l json
complete -c mctl -n "__fish_mctl_using_subcommand focused" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "dispatch" -d 'Dispatch a compositor command by name (mandir\'s internal dispatch table)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "log" -d 'File-logging controls (~/.local/state/mandir/logs/mandir-*.log)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "plugin" -d 'List / enable / disable plugins (~/.config/mandir/plugins/<name>/)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "run" -d 'One-shot Rhai script execution against the live compositor (W3.2)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "migrate" -d 'Translate a Hyprland or Sway/i3 config to mandir (W4.4)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "workspace" -d 'Select one workspace globally (bitmask-compatible syntax)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "client-workspace" -d 'Mutate the focused client\'s workspace assignment (advanced)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "layout" -d 'Set layout by index (0-based, matches the compositor\'s layout list)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "quit" -d 'Quit the compositor cleanly'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "reload" -d 'Reload `~/.config/mandir/config.conf`'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "theme" -d 'Live-swap the visual theme preset'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "session-save" -d 'Save global workspace and per-monitor layout state to session.json'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "session-load" -d 'Restore global workspace and per-monitor layout state from session.json'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "get" -d 'Raw IPC query — print one JSON reply and exit'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "watch" -d 'Stream state updates from mandir (runs until Ctrl-C)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "status" -d 'Print current status (one shot)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "actions" -d 'List every dispatch action mandir accepts (for binds and `mctl dispatch`)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "mirror" -d 'Mirror one output onto another (presentation mode)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "config" -d 'Config generation history — list, diff, or roll back `~/.config/mandir/config.conf`'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "config-errors" -d 'Show the running compositor\'s config diagnostics (niri-style)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "check-config" -d 'Validate the user\'s config (niri-style diagnostics)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "rules" -d 'Dry-run windowrules against an app_id / title pair'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "completions" -d 'Generate a shell-completion script (bash / zsh / fish / elvish / powershell)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "doctor" -d 'Health check — config, socket, version sync, GPU, services in one pass'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "clients" -d 'List every open window with workspace, monitor, app_id, title'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "outputs" -d 'List every connected output with mode, position, scale, layout'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "perf" -d 'Per-output frame counters: renders, empties, empty ratio, queue errors'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "focused" -d 'Print the focused window\'s app_id + title (terse, scriptable)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and not __fish_seen_subcommand_from dispatch log plugin run migrate workspace client-workspace layout quit reload theme session-save session-load get watch status actions mirror config config-errors check-config rules completions doctor clients outputs perf focused help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from log" -f -a "level" -d 'Set the file-log level live: error | warn | info | debug | trace'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from log" -f -a "enable" -d 'Turn file logging on, live'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from log" -f -a "disable" -d 'Turn file logging off, live'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from log" -f -a "path" -d 'Print the log directory and the current-session file path'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from log" -f -a "open" -d 'Open the log directory in the default file manager'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from plugin" -f -a "list" -d 'List discovered plugins + their enabled state (on-disk)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from plugin" -f -a "enable" -d 'Enable a plugin by name (takes effect on the next mandir start)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from plugin" -f -a "disable" -d 'Disable a plugin by name (takes effect on the next mandir start)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from mirror" -f -a "start" -d 'Start mirroring SOURCE onto TARGET (defaults: laptop → external)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from mirror" -f -a "toggle" -d 'Stop mirroring if active, else start like `start`'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from mirror" -f -a "stop" -d 'Stop mirroring; the target returns to the layout'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from mirror" -f -a "status" -d 'Print the running mirror (`--json`: the `mirror` IPC object)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from config" -f -a "list" -d 'List saved config.conf generations, newest first (index 0 = most recent)'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from config" -f -a "diff" -d 'Show a unified diff between a saved generation and the live file'
complete -c mctl -n "__fish_mctl_using_subcommand help; and __fish_seen_subcommand_from config" -f -a "rollback" -d 'Restore a saved generation to config.conf and reload'
