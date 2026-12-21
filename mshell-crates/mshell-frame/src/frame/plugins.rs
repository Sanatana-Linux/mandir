//! Plugin input handling for `Frame`: declarative plugin menus and resolving
//! a plugin by key. Called from `update_with_view`; the menu builder lives in
//! `build`.

use super::*;

impl Frame {
    /// Show a declarative plugin menu (`rows`) in the plugin-panel menu.
    pub(super) fn toggle_plugin_menu(
        &mut self,
        name: String,
        rows: Vec<CustomMenuRow>,
        widgets: &mut FrameWidgets,
        sender: &ComponentSender<Self>,
        root: &<Self as Component>::Root,
    ) {
        self.apply_plugin_layout(&name, widgets);
        let content = Self::build_plugin_menu_content(&rows, sender);
        self.plugin_panel_menu
            .sender()
            .send(MenuInput::SetExternalContent(content))
            .ok();
        self.toggle_menu(NPLUGIN_PANEL_MENU, widgets);
        self.sync_keyboard_mode(root);
    }

    pub(super) fn toggle_plugin_by_key(key: String, sender: &ComponentSender<Self>) {
        // Generic `mshellctl menu plugin <key>`: resolve the key to an
        // enabled plugin's derived widget (matching its composite key,
        // widget key, or full name) and open its declarative menu.
        let found = mshell_config::config_manager::config_manager()
            .config()
            .bars()
            .widgets()
            .custom_widgets()
            .get_untracked()
            .into_iter()
            .find(|c| {
                let Some(rest) = c.name.strip_prefix("plugin:") else {
                    return false;
                };
                if c.menu.is_empty() {
                    return false;
                }
                let (comp, w) = rest.rsplit_once(':').unwrap_or((rest, ""));
                rest == key || comp == key || w == key
            });
        match found {
            Some(c) => {
                sender.input(FrameInput::TogglePluginMenu {
                    name: c.name,
                    rows: c.menu,
                    min_width: c.panel_min_width,
                    max_height: c.panel_max_height,
                });
            }
            None => {
                tracing::warn!("menu plugin: no enabled plugin menu for key `{key}`")
            }
        }
    }
}
