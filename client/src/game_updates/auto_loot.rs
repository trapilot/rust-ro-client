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
    pub(crate) fn toggle_auto_loot(&mut self) {}

    pub(crate) fn update_auto_loot(&mut self, _delta: f32) {}
}
