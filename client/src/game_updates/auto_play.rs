use crate::App;
use ragnarok_game::auto_play::{AutoAction, AutoMonster, AutoNpc, AutoSkill, AutoView};
use ragnarok_game::entity::{EntityState, EntityType};
use ragnarok_network::{
    build_contact_npc_packet, build_npc_deal_type_packet, build_purchase_item_list_packet,
    build_use_skill_packet,
};
use std::collections::HashSet;

impl App {
    pub(crate) fn update_auto_play(&mut self, _delta: f32) {
        if !self.game.auto_play.is_enabled() {
            return;
        }
        let Some(view) = self.build_auto_view() else {
            return;
        };
        if view.dead {
            self.auto_play_player_died();
            return;
        }
        let now = self.start_time.elapsed().as_secs_f32();
        let actions = self.game.auto_play.tick(&view, now);
        self.dispatch_auto_actions(actions);
    }

    pub(crate) fn set_auto_play_enabled(&mut self, enabled: bool) {
        let Some(view) = self.build_auto_view() else {
            if !enabled {
                let actions = self.game.auto_play.set_enabled(false, &AutoView::default());
                self.dispatch_auto_actions(actions);
            }
            return;
        };
        let actions = self.game.auto_play.set_enabled(enabled, &view);
        self.dispatch_auto_actions(actions);
        let message = if enabled {
            "Tự động: bật"
        } else {
            "Tự động: tắt"
        };
        self.windows.chat_window.add_system(message.to_string());
    }

    pub(crate) fn stop_auto_play_by_hand(&mut self) {
        let actions = self.game.auto_play.stop_by_manual_input();
        self.dispatch_auto_actions(actions);
    }

    pub(crate) fn auto_play_map_changed(&mut self, map: &str) {
        let actions = self.game.auto_play.on_map_changed(map);
        self.dispatch_auto_actions(actions);
    }

    pub(crate) fn auto_play_player_died(&mut self) {
        let actions = self.game.auto_play.on_player_dead();
        self.dispatch_auto_actions(actions);
    }

    pub(crate) fn auto_play_note_hit(&mut self, target_gid: u32) {
        let now = self.start_time.elapsed().as_secs_f32();
        self.game.auto_play.note_hit(target_gid, now);
    }

    pub(crate) fn auto_play_deal_type(&mut self, npc_id: u32) -> bool {
        let now = self.start_time.elapsed().as_secs_f32();
        let handled = self.game.auto_play.on_deal_type_select(npc_id, now);
        self.finish_auto_shop_step(handled)
    }

    pub(crate) fn auto_play_buy_list(
        &mut self,
        npc_id: u32,
        items: &[(u16, i32, i32, u8)],
    ) -> bool {
        let Some(view) = self.build_auto_view() else {
            return false;
        };
        let now = self.start_time.elapsed().as_secs_f32();
        let handled = self.game.auto_play.on_buy_list(npc_id, items, &view, now);
        self.finish_auto_shop_step(handled)
    }

    pub(crate) fn auto_play_buy_result(&mut self, result: u8) -> bool {
        let now = self.start_time.elapsed().as_secs_f32();
        let handled = self.game.auto_play.on_buy_result(result, now);
        self.finish_auto_shop_step(handled)
    }

    fn finish_auto_shop_step(&mut self, handled: Option<Vec<AutoAction>>) -> bool {
        match handled {
            Some(actions) => {
                self.dispatch_auto_actions(actions);
                true
            }
            None => false,
        }
    }

    pub(crate) fn send_use_item(&mut self, index: u16) {
        if self.player_hidden() {
            return;
        }
        let account_id = self
            .game
            .session
            .login_session
            .as_ref()
            .map(|s| s.account_id)
            .unwrap_or(0);
        self.channel
            .send_packet(ragnarok_network::build_use_item_packet(
                index,
                account_id,
                self.active_packetver,
            ));
    }

    fn build_auto_view(&self) -> Option<AutoView> {
        let entities = &self.game.world.entities;
        let player = entities.player()?;
        let (px, py) = player.movement.cell_position();
        let now = self.start_time.elapsed().as_secs_f32();
        let character = &self.game.character;

        let mut monsters = Vec::new();
        let mut npcs = Vec::new();
        let mut players = HashSet::new();
        for entity in entities.iter() {
            let (x, y) = entity.movement.cell_position();
            let (x, y) = (i32::from(x), i32::from(y));
            match entity.entity_type {
                EntityType::Monster => monsters.push(AutoMonster {
                    gid: entity.id,
                    x,
                    y,
                    alive: entity.state() != EntityState::Dead && !entity.is_fading(),
                    is_pet: entity.is_pet,
                    target_gid: entity.target_gid,
                }),
                EntityType::Npc => {
                    if let Some(name) = &entity.name {
                        npcs.push(AutoNpc {
                            gid: entity.id,
                            name: name.clone(),
                            x,
                            y,
                        });
                    }
                }
                EntityType::Player => {
                    players.insert(entity.id);
                }
                _ => {}
            }
        }

        let skills = character
            .skills
            .skills()
            .iter()
            .filter(|s| s.level > 0)
            .map(|s| AutoSkill {
                skill: s.skill,
                level: s.level,
                sp_cost: i32::from(s.sp_cost),
                target_type: s.skill_target_type,
                ready: !character.cooldowns.is_on_cooldown(s.skill, now),
            })
            .collect();

        Some(AutoView {
            player_gid: player.id,
            cell: (i32::from(px), i32::from(py)),
            map: self.game.session.current_map.clone().unwrap_or_default(),
            dead: player.state() == EntityState::Dead,
            casting: matches!(
                player.state(),
                EntityState::Casting | EntityState::SkillExec
            ),
            hp: character.hp,
            max_hp: character.max_hp,
            sp: u32::from(character.sp),
            max_sp: u32::from(character.max_sp),
            zeny: i64::from(character.inventory.zeny),
            inventory: character
                .inventory
                .all_items()
                .iter()
                .map(|item| (item.index as u16, item.item_id, i32::from(item.count)))
                .collect(),
            skills,
            monsters,
            players,
            npcs,
            current_attack_target: self.game.combat.attack_target_id,
        })
    }

    fn dispatch_auto_actions(&mut self, actions: Vec<AutoAction>) {
        let pv = self.active_packetver;
        for action in actions {
            match action {
                AutoAction::Attack { target } => {
                    if self.game.combat.attack_target_id != Some(target) {
                        self.begin_attack(target, true);
                    }
                }
                AutoAction::UseItem { index } => self.send_use_item(index),
                AutoAction::SkillOnTarget {
                    skill,
                    level,
                    target,
                } => {
                    self.game.pending_casts.pending_skill = Some(skill);
                    self.game.pending_casts.pending_skill_level = Some(level);
                    self.game.combat.attack_target_id = Some(target);
                }
                AutoAction::SkillOnSelf { skill, level } => {
                    if let Some(gid) = self.game.world.entities.player_id() {
                        self.channel
                            .send_packet(build_use_skill_packet(skill, level, gid, pv));
                    }
                }
                AutoAction::MoveTo { x, y } => {
                    self.stop_attacking();
                    let (px, py) = self
                        .game
                        .world
                        .entities
                        .player()
                        .map(|e| e.movement.cell_position())
                        .unwrap_or((0, 0));
                    self.try_move_toward(x, y, px, py, 1);
                }
                AutoAction::ContactNpc { npc_id } => {
                    self.stop_attacking();
                    self.channel
                        .send_packet(build_contact_npc_packet(npc_id, pv));
                }
                AutoAction::SelectBuy { npc_id } => {
                    self.channel
                        .send_packet(build_npc_deal_type_packet(npc_id, 0, pv));
                }
                AutoAction::Buy { items } => {
                    self.channel
                        .send_packet(build_purchase_item_list_packet(&items, pv));
                }
                AutoAction::CloseShop => {
                    self.channel
                        .send_packet(build_purchase_item_list_packet(&[], pv));
                    self.windows.npc_dialog.dialog.close();
                }
                AutoAction::Notify { message } => self.windows.chat_window.add_system(message),
                AutoAction::Stopped => {
                    self.stop_attacking();
                    self.game.pending_casts.pending_skill = None;
                    self.game.pending_casts.pending_skill_level = None;
                }
            }
        }
    }
}
