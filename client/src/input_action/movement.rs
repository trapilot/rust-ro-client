use crate::App;
use crate::game_state::PendingMove;
use models::enums::EnumWithNumberValue;
use models::enums::action::ActionType;
use models::enums::skill_enums::SkillEnum;
use ragnarok_game::ailment;
use ragnarok_game::autocounter;
use ragnarok_game::companion::OwnerCommand;
use ragnarok_game::entity::EntityType;
use ragnarok_game::path::try_move_to_range;
use ragnarok_game::sprite_path::{OPTION_HIDE, hide_blocks_move};
use ragnarok_game::targeting::can_attack;
use ragnarok_network::{build_action_request_packet, build_request_move_packet};

impl App {
    pub(crate) fn is_local_player_incapacitated(&self) -> bool {
        self.game.world.entities.player().is_some_and(|p| {
            ailment::movement_blocked(p.body_state, p.rooted) || p.vending_board.is_some()
        })
    }

    /// The local player is Hiding (not cloaking) without Tunnel Drive: the
    /// server drops any walk request, so we never send one.
    pub(crate) fn player_hide_move_blocked(&self) -> bool {
        let effect_state = self
            .game
            .world
            .entities
            .player()
            .map(|p| p.effect_state)
            .unwrap_or(0);
        let knows_tunnel_drive = self
            .game
            .character
            .skills
            .get_skill(SkillEnum::RgTunneldrive)
            .is_some();
        hide_blocks_move(effect_state, knows_tunnel_drive)
    }

    /// The local player is Hiding: attack, pickup, sit/stand, item use and most
    /// skills are blocked while the bit is set.
    pub(crate) fn player_hidden(&self) -> bool {
        self.game
            .world
            .entities
            .player()
            .is_some_and(|p| p.effect_state & OPTION_HIDE != 0)
    }

    pub(crate) fn has_homunculus(&self) -> bool {
        self.game
            .companions
            .homunculus
            .as_ref()
            .is_some_and(|h| !h.vaporized && h.gid != 0)
    }

    pub(crate) fn has_mercenary(&self) -> bool {
        self.game
            .companions
            .mercenary
            .as_ref()
            .is_some_and(|m| m.gid != 0)
    }

    pub(crate) fn issue_owner_command(&mut self, is_mercenary: bool, hovered_target: Option<u32>) {
        let reserved = self.input.shift_pressed;
        let player_id = self.game.world.entities.player_id();

        // An attackable target under the cursor becomes an attack order; anything
        // else is a move order to the hovered cell. Shift queues the command
        // behind the current action instead of replacing it.
        let attack_target = hovered_target.and_then(|gid| {
            let entity = self.game.world.entities.get(gid)?;
            let attackable = match entity.entity_type {
                EntityType::Monster => true,
                EntityType::Player => {
                    can_attack(entity, &self.game.session.map_properties, player_id)
                }
                _ => false,
            };
            attackable.then_some(gid)
        });

        let idx = usize::from(is_mercenary);
        if let Some(target) = attack_target {
            // Attacking takes two clicks: the first arms the target and shows the
            // indicator, the second confirms it. Shift skips that and queues at once.
            if reserved {
                self.push_owner_command_to(is_mercenary, OwnerCommand::attack(target), true);
            } else if self.game.companions.companion_attack_target[idx] == Some(target) {
                self.game.companions.companion_attack_target[idx] = None;
                self.push_owner_command_to(is_mercenary, OwnerCommand::attack(target), false);
            } else {
                self.game.companions.companion_attack_target[idx] = Some(target);
                self.game.companions.companion_move_marker[idx] = None;
            }
        } else if let Some((x, y)) = self.hovered_cell() {
            if !reserved {
                self.game.companions.companion_attack_target[idx] = None;
                self.game.companions.companion_move_marker[idx] = Some((x, y));
            }
            self.push_owner_command_to(is_mercenary, OwnerCommand::move_to(x, y), reserved);
        }
    }

    /// Send a command to one companion (homunculus when `is_mercenary` is false).
    pub(crate) fn push_owner_command_to(
        &mut self,
        is_mercenary: bool,
        cmd: OwnerCommand,
        reserved: bool,
    ) {
        let ai = if is_mercenary {
            self.game
                .companions
                .mercenary
                .as_mut()
                .filter(|m| m.gid != 0)
                .map(|m| &mut m.ai)
        } else {
            self.game
                .companions
                .homunculus
                .as_mut()
                .filter(|h| !h.vaporized && h.gid != 0)
                .map(|h| &mut h.ai)
        };
        let Some(ai) = ai else {
            tracing::info!(
                "push_owner_command_to: no companion AI (is_mercenary={is_mercenary}) — dropped"
            );
            return;
        };
        tracing::info!("push_owner_command_to: is_mercenary={is_mercenary} reserved={reserved}");
        if reserved {
            ai.push_reserved(cmd);
        } else {
            ai.push_command(cmd);
        }
    }

    pub(crate) fn companion_is_patrolling(&self, is_mercenary: bool) -> bool {
        if is_mercenary {
            self.game
                .companions
                .mercenary
                .as_ref()
                .is_some_and(|m| m.ai.is_patrolling())
        } else {
            self.game
                .companions
                .homunculus
                .as_ref()
                .is_some_and(|h| h.ai.is_patrolling())
        }
    }

    pub(crate) fn initiate_attack(&mut self, target_id: u32) {
        let locked = self.game.prefs.noctrl_mode || self.input.ctrl_pressed;
        self.begin_attack(target_id, locked);
    }

    /// The server walks the character to the target and swings, so only the order
    /// goes out here, never a move.
    pub(crate) fn begin_attack(&mut self, target_id: u32, locked: bool) {
        if self.player_hidden() {
            return;
        }
        self.game.walk_prediction.reset();

        if self.game.combat.attack_request_sent {
            let previous_target = self.game.combat.attack_target_id;
            if previous_target.is_some_and(|id| id != target_id) {
                self.stop_attacking();
            }
        }

        self.game.pending_casts.pending_pickup_item_id = None;
        self.game.combat.queued_move = None;
        self.game.combat.attack_is_locked = locked;
        self.game.combat.attack_request_sent = false;

        if self.attack_target_cell(target_id).is_none() {
            return;
        }
        self.send_attack_packet(target_id, locked);
        self.game.combat.attack_target_id = Some(target_id);
        self.game.combat.attack_request_cooldown = 0.3;
    }

    pub(crate) fn send_attack_packet(&mut self, target_id: u32, locked: bool) {
        self.game.combat.last_attacked_enemy = Some(target_id);
        self.game.combat.attack_request_sent = true;
        self.game.combat.attack_request_repeat = locked;
        self.game.combat.attack_standing_secs = 0.0;
        let action = if locked {
            ActionType::AttackRepeat
        } else {
            ActionType::Attack
        };
        self.channel
            .send_packet(build_action_request_packet(target_id, action.value() as u8));
    }

    /// Drops the local attack target; a lock-on cancel goes out only when the
    /// server is still repeating an attack on our behalf.
    pub(crate) fn stop_attacking(&mut self) {
        self.game.combat.attack_target_id = None;
        self.game.combat.attack_standing_secs = 0.0;
        if !self.game.combat.attack_request_sent {
            return;
        }
        self.game.combat.attack_request_sent = false;
        if !std::mem::take(&mut self.game.combat.attack_request_repeat) {
            return;
        }
        self.channel
            .send_packet(ragnarok_network::build_cancel_lockon_packet());
    }

    /// The only place a walk request leaves the client. A repeat of the request
    /// still awaiting its ack is dropped: every duplicate replays a step on the server.
    pub(crate) fn request_move(&mut self, dest_x: u16, dest_y: u16) -> bool {
        let now = self.start_time.elapsed().as_secs_f32();
        let ack_timeout = self.config.custom.walk_prediction.ack_timeout_secs;
        let dest = (dest_x, dest_y);
        if let Some(pending) = self.game.combat.pending_move
            && pending.dest == dest
            && now - pending.sent_at < ack_timeout
        {
            return true;
        }
        self.channel
            .send_packet(build_request_move_packet(dest_x, dest_y));
        self.game.combat.pending_move = Some(PendingMove { dest, sent_at: now });
        true
    }

    pub(crate) fn try_move_toward(
        &mut self,
        target_x: i32,
        target_y: i32,
        px: u16,
        py: u16,
        range: i32,
    ) -> bool {
        if autocounter::player_in_autocounter(&self.game.world.entities) {
            self.dispel_autocounter();
            return false;
        }
        if self.is_local_player_incapacitated()
            || self.player_hide_move_blocked()
            || self
                .game
                .world
                .entities
                .player()
                .is_some_and(|p| p.is_move_locked())
        {
            return false;
        }
        self.game.walk_prediction.reset();
        let grid = match &self.game.session.walk_grid {
            Some(g) => g,
            None => return false,
        };
        if let Some(move_action) = try_move_to_range(grid, px, py, target_x, target_y, range) {
            let already_heading_there = self
                .game
                .world
                .entities
                .player()
                .filter(|p| p.movement.is_moving())
                .and_then(|p| p.movement.destination())
                == Some((move_action.dest_x, move_action.dest_y));
            if !already_heading_there {
                self.request_move(move_action.dest_x, move_action.dest_y);
            }
            true
        } else {
            false
        }
    }
}
