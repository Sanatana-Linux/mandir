//! Custom-widget dropdown menus for `Frame`: build the command rows and show
//! them in the first-class custom menu surface. Called from `update_with_view`;
//! the row builder lives in `build`.

use super::*;

impl Frame {
    /// Show a custom widget's dropdown menu (`rows`) in the custom menu.
    pub(super) fn toggle_custom_menu(
        &mut self,
        rows: Vec<CustomMenuRow>,
        min_width: i32,
        max_height: i32,
        widgets: &mut FrameWidgets,
        sender: &ComponentSender<Self>,
        root: &<Self as Component>::Root,
    ) {
        if min_width > 0 {
            self.custom_menu
                .sender()
                .send(MenuInput::SetMinimumWidth(min_width))
                .ok();
        }
        if max_height > 0 {
            self.custom_menu
                .sender()
                .send(MenuInput::SetMaximumHeight(max_height))
                .ok();
        }
        let content = Self::build_custom_menu_content(&rows, sender);
        self.custom_menu
            .sender()
            .send(MenuInput::SetExternalContent(content))
            .ok();
        self.toggle_menu(NCUSTOM_MENU, widgets);
        self.sync_keyboard_mode(root);
    }
}
