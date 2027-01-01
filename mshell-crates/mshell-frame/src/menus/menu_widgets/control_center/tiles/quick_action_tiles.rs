//! Test-only mapping from toggle-style quick actions to Control Center tiles.

use super::registry::TileId;
use mshell_config::schema::menu_widgets::QuickActionWidget;

/// The toggle-style quick actions and the tile that provides each toggle.
pub(crate) const QUICK_ACTION_TILES: &[(QuickActionWidget, TileId)] = &[
    (QuickActionWidget::AirplaneMode, TileId::AirplaneMode),
    (QuickActionWidget::DoNotDisturb, TileId::Dnd),
    (QuickActionWidget::ColorPicker, TileId::ColorPicker),
    (QuickActionWidget::IdleInhibitor, TileId::KeepAwake),
];

/// The tile that provides quick action `qa`, if it is a toggle.
pub(crate) fn tile_for_quick_action(qa: &QuickActionWidget) -> Option<TileId> {
    QUICK_ACTION_TILES
        .iter()
        .find(|(quick_action, _)| quick_action == qa)
        .map(|(_, tile)| *tile)
}
