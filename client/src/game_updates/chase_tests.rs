use crate::App;
use crate::config::Config;
use models::enums::EnumWithMaskValueU16;
use models::enums::cell::CellType;
use ragnarok_formats::gat::{GatCell, GatFile};
use ragnarok_game::app_state::AppState;
use ragnarok_game::entity::{Entity, EntityState, EntityType};
use ragnarok_game::path::path_search;
use ragnarok_network::session::Session;
use ragnarok_network::{NetworkCommand, build_request_move_packet};
use tokio::sync::mpsc;

const PACKETVER: u32 = 20111102;
const SPAWN: (u16, u16) = (50, 50);
const PLAYER_ID: u32 = 150_000;
const MOB_ID: u32 = 90_001;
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
    Entity::new(
        id,
        entity_type,
        0,
        1,
        1,
        0,
        0,
        0,
        0,
        0,
        0,
        x,
        y,
        0,
        150,
    )
}

fn chasing_app(mob: (u16, u16), walking_to: (u16, u16)) -> (App, mpsc::UnboundedReceiver<NetworkCommand>) {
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
    app.game.world.entities.set_player_id(PLAYER_ID);
    app.game.world.entities.insert(entity(PLAYER_ID, EntityType::Player, SPAWN));
    app.game.world.entities.insert(entity(MOB_ID, EntityType::Monster, mob));

    let path = path_search(
        app.game.session.gat.as_ref().unwrap(),
        SPAWN.0,
        SPAWN.1,
        walking_to.0,
        walking_to.1,
    );
    let player = app.game.world.entities.player_mut().unwrap();
    player.movement.start_move(path, 0.0);
    player.set_state(EntityState::Moving);

    app.game.combat.attack_target_id = Some(MOB_ID);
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

#[test]
fn chase_does_not_resend_move_when_dest_still_in_range() {
    let (mut app, mut rx) = chasing_app((60, 51), (57, 50));

    app.check_pending_attack(0.016);

    assert!(drain(&mut rx).is_empty());
}

#[test]
fn chase_resends_move_once_per_interval() {
    let (mut app, mut rx) = chasing_app((65, 50), (57, 50));

    app.check_pending_attack(0.016);
    app.check_pending_attack(0.016);

    assert_eq!(
        drain(&mut rx),
        vec![build_request_move_packet(62, 50, PACKETVER)]
    );
}
