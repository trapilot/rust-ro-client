use crate::App;
use ragnarok_game::floor_item::FloorItem;
use std::collections::HashSet;

pub(crate) fn pick_loot_item<'a>(
    _items: impl Iterator<Item = &'a FloorItem>,
    _center: (u16, u16),
    _player_cell: (u16, u16),
    _radius: u16,
    _tried: &HashSet<u32>,
) -> Option<u32> {
    None
}

impl App {
    pub(crate) fn toggle_auto_loot(&mut self) {
        let combat = &mut self.game.combat;
        combat.auto_loot_enabled = !combat.auto_loot_enabled;
        combat.auto_loot_scan_cooldown = 0.0;
        combat.auto_loot_hold = 0.0;
        combat.auto_loot_tried.clear();
        let message = if combat.auto_loot_enabled {
            let radius = self.config.custom.auto_loot.radius_cells;
            format!("Auto loot: ON (radius {radius} cells)")
        } else {
            "Auto loot: OFF".to_string()
        };
        self.windows.chat_window.add_system(message);
    }

    pub(crate) fn update_auto_loot(&mut self, _delta: f32) {}
}
