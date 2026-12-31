// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║ app-workspaces — a mandir COMPOSITOR PLUGIN (example)                       ║
// ╚═══════════════════════════════════════════════════════════════════════════╝
//
// What a plugin IS: this file + the plugin.toml next to it, in
//   ~/.config/mandir/plugins/app-workspaces/
// mandir loads it at startup (same Rhai engine + hooks as ~/.config/mandir/
// init.rhai); `mctl plugin list / enable / disable` see + toggle it.
//
// What it DOES: when one of the listed apps opens, move its window to a
// fixed "home" workspace — so your media / chat windows always land in the same
// place without you dragging them. The window moves there but you stay on
// your current workspace (it waits on its home workspace until you switch).
//
// Find an app's id with:  mctl clients
// Edit the table below to taste. Set a workspace to 0 to leave an app where it is.

fn home_workspace(app) {
    if app == "Spotify"  { return 8; }   // music → workspace 8
    if app == "ferdium"  { return 9; }   // messengers → workspace 9
    if app == "webcord"  { return 5; }   // Discord → workspace 5
    return 0;                            // everything else: don't move
}

on_window_open(|| {
    let app = focused_appid();
    let workspace_id = home_workspace(app);
    if workspace_id > 0 {
        // Move the new window to its home workspace without switching.
        dispatch("move_to_workspace", [workspace(workspace_id)]);
    }
});

print("plugin app-workspaces loaded");
