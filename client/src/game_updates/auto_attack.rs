use crate::App;
use ragnarok_game::entity::Entity;

pub(crate) fn pick_auto_target<'a>(
    _entities: impl Iterator<Item = &'a Entity>,
    _anchor: (u16, u16),
    _player_cell: (u16, u16),
    _radius: u16,
) -> Option<u32> {
    None
}

impl App {
    pub(crate) fn toggle_auto_attack(&mut self) {}

    pub(crate) fn update_auto_attack(&mut self, _delta: f32) {}
}
