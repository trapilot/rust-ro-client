use crate::App;
use ragnarok_game::entity::{Entity, EntityState, EntityType};

fn chebyshev(a: (u16, u16), b: (u16, u16)) -> u16 {
    a.0.abs_diff(b.0).max(a.1.abs_diff(b.1))
}

fn is_huntable(entity: &Entity) -> bool {
    entity.entity_type == EntityType::Monster
        && !entity.is_pet
        && entity.state() != EntityState::Dead
        && !entity.is_fading()
}

pub(crate) fn pick_auto_target<'a>(
    entities: impl Iterator<Item = &'a Entity>,
    anchor: (u16, u16),
    player_cell: (u16, u16),
    radius: u16,
) -> Option<u32> {
    entities
        .filter(|e| is_huntable(e))
        .filter(|e| chebyshev(e.movement.cell_position(), anchor) <= radius)
        .min_by_key(|e| (chebyshev(e.movement.cell_position(), player_cell), e.id))
        .map(|e| e.id)
}

impl App {
    pub(crate) fn toggle_auto_attack(&mut self) {
        if self.game.combat.auto_attack_anchor.is_some() {
            self.stop_attacking();
            self.disable_auto_attack();
            return;
        }
        let Some(cell) = self
            .game
            .world
            .entities
            .player()
            .map(|p| p.movement.cell_position())
        else {
            return;
        };
        self.game.combat.auto_attack_anchor = Some(cell);
        self.game.combat.auto_attack_scan_cooldown = 0.0;
        self.game.combat.auto_attack_paused = false;
        self.game.combat.auto_loot_tried.clear();
        self.game.combat.auto_loot_hold = 0.0;
        self.game.combat.auto_loot_scan_cooldown = 0.0;
        let radius = self.config.custom.auto_attack.radius_cells;
        self.windows
            .chat_window
            .add_system(format!("Auto attack: ON (radius {radius} cells)"));
    }

    fn disable_auto_attack(&mut self) {
        self.game.combat.auto_attack_anchor = None;
        self.game.combat.auto_attack_paused = false;
        self.windows
            .chat_window
            .add_system("Auto attack: OFF".to_string());
    }

    pub(crate) fn update_auto_attack(&mut self, delta: f32) {
        let Some(anchor) = self.game.combat.auto_attack_anchor else {
            return;
        };
        let Some(player) = self.game.world.entities.player() else {
            self.disable_auto_attack();
            return;
        };
        let state = player.state();
        let player_cell = player.movement.cell_position();
        let player_moving = player.movement.is_moving();
        if state == EntityState::Dead {
            self.disable_auto_attack();
            return;
        }
        if self.input.left_mouse_down {
            self.game.combat.auto_attack_paused = true;
            return;
        }
        if self.game.combat.auto_attack_paused {
            self.game.combat.auto_attack_paused = false;
            self.game.combat.auto_attack_scan_cooldown = 0.0;
        }

        let loot_on = self.game.combat.auto_loot_enabled;
        if loot_on && self.game.combat.auto_loot_hold > 0.0 {
            self.game.combat.auto_loot_hold = (self.game.combat.auto_loot_hold - delta).max(0.0);
            return;
        }

        self.game.combat.auto_attack_scan_cooldown -= delta;
        if self.game.combat.auto_attack_scan_cooldown > 0.0 {
            return;
        }
        let settings = &self.config.custom.auto_attack;
        let (radius, leash) = (settings.radius_cells, settings.leash_cells);
        self.game.combat.auto_attack_scan_cooldown = settings.scan_interval_secs;

        if self.game.pending_casts.pending_skill.is_some()
            || self.game.casting_blocks_action()
            || matches!(state, EntityState::Sitting | EntityState::SkillExec)
        {
            return;
        }
        if loot_on && self.game.pending_casts.pending_pickup_item_id.is_some() {
            return;
        }

        if let Some(target_id) = self.game.combat.attack_target_id {
            let target = self
                .game
                .world
                .entities
                .get(target_id)
                .filter(|e| is_huntable(e));
            let target_in_zone =
                target.is_some_and(|e| chebyshev(e.movement.cell_position(), anchor) <= radius);
            if target_in_zone {
                return;
            }
            let target_gone = target.is_none();
            self.stop_attacking();
            if loot_on && target_gone {
                self.game.combat.auto_loot_hold = self.config.custom.auto_loot.loot_wait_secs;
                return;
            }
        }

        if loot_on && self.next_loot_item(anchor, player_cell).is_some() {
            return;
        }

        let target = pick_auto_target(self.game.world.entities.iter(), anchor, player_cell, radius);
        if let Some(target_id) = target {
            self.begin_attack(target_id, true);
        } else if !player_moving && chebyshev(player_cell, anchor) > leash {
            self.request_move(anchor.0, anchor.1);
        }
    }
}
