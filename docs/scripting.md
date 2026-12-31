# Scripting

Mandir embeds a [Rhai](https://rhai.rs/) interpreter — pure-Rust, with no file or FFI access of its own. Drop a script at `~/.config/mandir/init.rhai`; mandir evaluates it at startup and keeps any registered hooks alive across the session. Scripts and plugins are trusted code, though: `spawn(cmd)` runs a shell command and `dispatch(...)` reaches every compositor action, so only run scripts and install plugins you would run as a shell script.

For the design rationale (why Rhai over Lua, the recursion-guard pattern, phase rollout history), see [Scripting engine — design notes](scripting-design.md).

## Init script

```rhai
// Assign Spotify to workspace 8
on_window_open(|| {
    if focused_appid() == "spotify" {
        dispatch("move_to_workspace_and_view", [workspace(8)]);
    }
});

// Tell the bar when entering workspace 9
on_workspace_switch(|| {
    if current_workspace() == 9 {
        spawn("pkill -SIGUSR1 waybar");
    }
});

// Keep a notepad ready on the side monitor
if monitor_count() >= 2 {
    spawn("kitty --class scratch-notes -e nvim ~/notes.md");
}
```

A complete annotated example lives at [`contrib/scripts/init.example.rhai`](https://github.com/kenanpelit/mandir/blob/main/contrib/scripts/init.example.rhai).

## Bindings

### Dispatch

```rhai
dispatch("action_name");                    // zero-arg
dispatch("action_name", [arg1, arg2]);      // with args (mirrors `bind = ...`)

spawn("kitty");                             // shell-style spawn helper
workspace(n);                               // workspace mask helper — workspace(3) == 4
```

Anything in `mctl actions` is callable. `mctl actions --verbose` enumerates every action with example arg shapes.

### Read-only state

```rhai
current_workspace()        // globally active workspace index (1..=9 for typical configs)
current_workspacemask()    // bitmask form
focused_appid()            // String, "" if nothing focused
focused_title()
focused_monitor_name()
monitor_count()
monitor_names()            // Array<String>
client_count()
```

### Event hooks

Each hook fires from a well-defined event site; the body runs synchronously on the compositor mainloop, so keep it cheap.

| Hook | Fires from | Args |
|---|---|---|
| `on_focus_change(fn())` | `focus_surface`, post-IPC-broadcast, gated on `prev != new` | none |
| `on_workspace_switch(fn())` | global workspace switch, after arrange + IPC (`on_tag_switch` is a compatibility alias) | none |
| `on_window_open(fn())` | `finalize_initial_map`, after window-rules + focus | none |
| `on_window_close(fn())` | after the client is gone, focus has shifted, arrange has run | `(app_id: String, title: String)` |

Re-entrancy is guarded automatically: a hook that calls `dispatch(...)` and triggers another event will see the inner hook as a no-op rather than recursing. (Implementation: thread-local Option-take/restore.) For the same reason `dispatch("run_script", ...)` from inside a hook or script is ignored with a warning. Registering the same function from the same file again (for example a hook body that calls `on_focus_change(...)`) replaces the earlier copy, and each event keeps at most 64 hooks; further registrations are dropped with a warning.

## Live edit

```bash
mctl run ~/.config/mandir/test.rhai
```

Eval a script against the live engine — handy for prototyping. Hook registrations inside the script persist after the run, so you can iterate on a hook without restarting mandir: running the same file again replaces the hooks its previous run registered (it doesn't add copies), and a hook edited out of the file is gone after the next run. Falls back to standing up a fresh engine if `init.rhai` was never loaded.

## Plugin packaging

```
~/.config/mandir/plugins/
├── auto-monocle/
│   ├── plugin.toml          # name, version, description, enabled
│   └── init.rhai
├── focus-history-osd/
│   ├── plugin.toml
│   └── init.rhai
└── tag-1-no-anim/
    ├── plugin.toml
    └── init.rhai
```

Each plugin's `init.rhai` runs against the same engine `init.rhai` uses — so plugins can layer hooks on top of (and alongside) your own. `plugin.toml` is a minimal manifest:

```toml
name        = "auto-monocle"
version     = "0.1.0"
description = "Switch to monocle layout when only one window is on the focused workspace."
enabled     = true
```

Compile / runtime errors per-plugin don't take down the loader — bad plugins log a warning and the rest still load.

Manage installed plugins with `mctl plugin`:

```bash
mctl plugin list                 # discovered plugins + on-disk enabled state
mctl plugin disable auto-monocle # flip enabled=false (takes effect next start)
mctl plugin enable  auto-monocle
```

### Example: `app-workspaces`

A complete, copy-pasteable plugin — when a chosen app opens, move its window
to a fixed "home" workspace, so your media / chat windows always land in the same
place. Two files in `~/.config/mandir/plugins/app-workspaces/`:

```toml title="plugin.toml"
name        = "app-workspaces"
version     = "1.0.0"
description = "Send chosen apps to their home workspace when they open"
enabled     = true
```

```rhai title="init.rhai"
// Edit the table (app-id → workspace). Find an app's id with `mctl clients`.
// Set a workspace to 0 to leave that app where it is.
fn home_workspace(app) {
    if app == "Spotify"  { return 8; }   // music   → workspace 8
    if app == "ferdium"  { return 9; }   // chats   → workspace 9
    if app == "webcord"  { return 5; }   // Discord → workspace 5
    return 0;
}

on_window_open(|| {
    let ws = home_workspace(focused_appid());
    if ws > 0 {
        // Moves the just-opened window to workspace `ws` (you stay put).
        dispatch("move_to_workspace", [workspace(ws)]);
    }
});
```

After `mctl plugin list` shows it, restart mandir (relogin) to load it.

## Output

`print(...)` and `debug(...)` from inside a script land in `journalctl -u mandir` at info / debug level respectively. Useful for "why didn't my hook fire?" debugging.

```rhai
on_window_open(|| {
    print(`opened: ${focused_appid()}`);
});
```

```bash
journalctl --user -u mandir -f | grep mandir::scripting
```

See the [IPC reference](ipc.md) for compositor control alongside scripts.
