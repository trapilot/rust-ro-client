use crate::App;
use crate::config::Config;
use models::enums::action::ActionType;
use models::enums::cell::CellType;
use models::enums::{EnumWithMaskValueU16, EnumWithNumberValue};
use ragnarok_formats::gat::{GatCell, GatFile};
use ragnarok_game::app_state::AppState;
use ragnarok_game::entity::{Entity, EntityState, EntityType};
use ragnarok_network::session::Session;
use ragnarok_network::{
    NetworkCommand, build_action_request_packet, build_req_mob_status_packet,
    build_request_move_packet,
};
use tokio::sync::mpsc;

const PACKETVER: u32 = 20111102;
const SPAWN: (u16, u16) = (50, 50);
const PLAYER_ID: u32 = 150_000;
const OLD_MOB_ID: u32 = 90_001;
const NEW_MOB_ID: u32 = 90_002;
const RANGE: i16 = 3;

fn flat_gat() -> GatFile {
    GatFile {
        version: (1, 2),
        width: 100,
        height: 100,
        cells: (0..100 * 100)
            .map(|_| GatCell {
                height_sw: 0.0,
                height_se: 0.0,
                height_nw: 0.0,
                height_ne: 0.0,
                cell_flags: CellType::Walkable.as_flag(),
            })
            .collect(),
    }
}

fn entity(id: u32, entity_type: EntityType, (x, y): (u16, u16)) -> Entity {
    Entity::new(id, entity_type, 0, 1, 1, 0, 0, 0, 0, 0, 0, x, y, 0, 150)
}

fn attack_app(
    player_state: EntityState,
    new_mob: (u16, u16),
) -> (App, mpsc::UnboundedReceiver<NetworkCommand>) {
    let mut app = App::new(Config::default());
    let (tx, mut rx) = mpsc::unbounded_channel();
    app.channel.cmd_tx = Some(tx);
    app.active_packetver = PACKETVER;
    app.game.session.app_state = AppState::InGame;
    let mut session = Session::new(PACKETVER);
    session.account_id = 2_000_000;
    session.char_id = 150_000;
    session.map_name = "prt_fild03.gat".to_string();
    app.game.session.login_session = Some(session);
    app.game.session.gat = Some(flat_gat());
    app.game.prefs.noctrl_mode = true;
    app.game.world.entities.set_player_id(PLAYER_ID);
    app.game
        .world
        .entities
        .insert(entity(PLAYER_ID, EntityType::Player, SPAWN));
    app.game
        .world
        .entities
        .insert(entity(OLD_MOB_ID, EntityType::Monster, (51, 50)));
    app.game
        .world
        .entities
        .insert(entity(NEW_MOB_ID, EntityType::Monster, new_mob));
    app.game
        .world
        .entities
        .player_mut()
        .unwrap()
        .set_state(player_state);

    app.game.combat.attack_target_id = Some(OLD_MOB_ID);
    app.game.combat.last_attacked_enemy = Some(OLD_MOB_ID);
    app.game.combat.attack_is_locked = true;
    app.game.combat.attack_range = RANGE;
    app.game.combat.attack_request_cooldown = 0.0;
    drain(&mut rx);
    (app, rx)
}

fn drain(rx: &mut mpsc::UnboundedReceiver<NetworkCommand>) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    while let Ok(cmd) = rx.try_recv() {
        if let NetworkCommand::SendPacket(bytes) = cmd {
            out.push(bytes);
        }
    }
    out
}

fn status_request(target_id: u32) -> Vec<u8> {
    build_req_mob_status_packet(target_id, PACKETVER)
}

fn attack_packet(target_id: u32) -> Vec<u8> {
    build_action_request_packet(target_id, ActionType::AttackRepeat.value() as u8, PACKETVER)
}

#[test]
fn click_other_mob_mid_swing_switches_target() {
    let (mut app, mut rx) = attack_app(EntityState::Attacking, (70, 50));

    app.initiate_attack(NEW_MOB_ID);

    assert_eq!(
        drain(&mut rx),
        vec![attack_packet(NEW_MOB_ID), status_request(NEW_MOB_ID)]
    );
    assert_eq!(app.game.combat.attack_target_id, Some(NEW_MOB_ID));
}

#[test]
fn click_other_mob_in_range_switches_target() {
    let (mut app, mut rx) = attack_app(EntityState::Attacking, (52, 50));

    app.initiate_attack(NEW_MOB_ID);

    assert_eq!(
        drain(&mut rx),
        vec![attack_packet(NEW_MOB_ID), status_request(NEW_MOB_ID)]
    );
    assert_eq!(app.game.combat.attack_target_id, Some(NEW_MOB_ID));
}

#[test]
fn click_far_mob_when_free_walks_toward_it() {
    let (mut app, mut rx) = attack_app(EntityState::Standing, (70, 50));

    app.initiate_attack(NEW_MOB_ID);

    assert_eq!(
        drain(&mut rx),
        vec![
            build_request_move_packet(67, 50, PACKETVER),
            status_request(NEW_MOB_ID)
        ]
    );
    assert_eq!(app.game.combat.attack_target_id, Some(NEW_MOB_ID));
}

#[test]
fn switched_target_is_chased_after_swing_ends() {
    let (mut app, mut rx) = attack_app(EntityState::Attacking, (70, 50));
    app.initiate_attack(NEW_MOB_ID);
    drain(&mut rx);
    app.game
        .world
        .entities
        .player_mut()
        .unwrap()
        .set_state(EntityState::Standing);

    app.check_pending_attack(0.5);

    assert_eq!(
        drain(&mut rx),
        vec![build_request_move_packet(67, 50, PACKETVER)]
    );
}
