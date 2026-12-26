use crate::App;
use ragnarok_game::entity::EntityState;
use ragnarok_game::floor_item::FloorItem;
use std::collections::HashSet;

fn chebyshev(a: (u16, u16), b: (u16, u16)) -> u16 {
    a.0.abs_diff(b.0).max(a.1.abs_diff(b.1))
}

fn item_cell(item: &FloorItem) -> Option<(u16, u16)> {
    Some((u16::try_from(item.x).ok()?, u16::try_from(item.y).ok()?))
}

pub(crate) fn pick_loot_item<'a>(
    items: impl Iterator<Item = &'a FloorItem>,
    center: (u16, u16),
    player_cell: (u16, u16),
    radius: u16,
    tried: &HashSet<u32>,
) -> Option<u32> {
    items
        .filter(|item| !tried.contains(&item.id))
        .filter_map(|item| Some((item.id, item_cell(item)?)))
        .filter(|(_, cell)| chebyshev(*cell, center) <= radius)
        .min_by_key(|(id, cell)| (chebyshev(*cell, player_cell), *id))
        .map(|(id, _)| id)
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
            if combat.auto_attack_anchor.is_none() {
                format!("Auto loot: ON (radius {radius} cells, waits for Auto attack)")
            } else {
                format!("Auto loot: ON (radius {radius} cells)")
            }
        } else {
            "Auto loot: OFF".to_string()
        };
        self.windows.chat_window.add_system(message);
    }

    pub(crate) fn next_loot_item(
        &self,
        center: (u16, u16),
        player_cell: (u16, u16),
    ) -> Option<u32> {
        pick_loot_item(
            self.game.world.floor_items.values(),
            center,
            player_cell,
            self.config.custom.auto_loot.radius_cells,
            &self.game.combat.auto_loot_tried,
        )
    }

    pub(crate) fn update_auto_loot(&mut self, delta: f32) {
        if !self.game.combat.auto_loot_enabled {
            return;
        }
        let Some(anchor) = self.game.combat.auto_attack_anchor else {
            return;
        };
        self.game.combat.auto_loot_scan_cooldown -= delta;
        if self.game.combat.auto_loot_scan_cooldown > 0.0 {
            return;
        }
        self.game.combat.auto_loot_scan_cooldown = self.config.custom.auto_loot.scan_interval_secs;

        let Some(player) = self.game.world.entities.player() else {
            return;
        };
        let state = player.state();
        let player_cell = player.movement.cell_position();
        if state == EntityState::Dead
            || matches!(state, EntityState::Sitting | EntityState::SkillExec)
            || self.player_hidden()
            || self.input.left_mouse_down
            || self.game.pending_casts.pending_pickup_item_id.is_some()
            || self.game.pending_casts.pending_skill.is_some()
            || self.game.casting_blocks_action()
        {
            return;
        }

        if let Some(target_id) = self.game.combat.attack_target_id {
            let target_alive = self
                .game
                .world
                .entities
                .get(target_id)
                .is_some_and(|e| e.state() != EntityState::Dead && !e.is_fading());
            if target_alive {
                return;
            }
        }

        let floor_items = &self.game.world.floor_items;
        self.game
            .combat
            .auto_loot_tried
            .retain(|id| floor_items.contains_key(id));

        let Some(item_id) = self.next_loot_item(anchor, player_cell) else {
            return;
        };
        if self.game.combat.attack_target_id.is_some() {
            self.stop_attacking();
        }
        self.game.combat.auto_loot_tried.insert(item_id);
        self.game.pending_casts.pending_pickup_item_id = Some(item_id);
        self.check_pending_pickup();
    }
}
