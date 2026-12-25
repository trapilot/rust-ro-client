use crate::App;
use crate::config::Config;
use models::enums::EnumWithMaskValueU16;
use models::enums::cell::CellType;
use ragnarok_formats::gat::{GatCell, GatFile};
use ragnarok_game::app_state::AppState;
use ragnarok_game::entity::{Entity, EntityState, EntityType};
use ragnarok_game::path::try_move_to;
use ragnarok_game::scheduled_hit::ScheduledHit;
use ragnarok_game::walk_prediction::Reconcile;
use ragnarok_network::{NetworkCommand, build_request_move_packet};
use tokio::sync::mpsc;

pub(super) const PLAYER_ID: u32 = 1000;
pub(super) const MONSTER_ID: u32 = 2000;
const CHAR_ID: u32 = 150_000;

fn open_field(size: i32) -> GatFile {
    let flags = CellType::Walkable.as_flag() | CellType::Shootable.as_flag();
    GatFile {
        version: (1, 2),
        width: size,
        height: size,
        cells: (0..size * size)
            .map(|_| GatCell {
                height_sw: 0.0,
                height_se: 0.0,
                height_nw: 0.0,
                height_ne: 0.0,
                cell_flags: flags,
            })
            .collect(),
    }
}

pub(super) fn in_game(config: Config) -> (App, mpsc::UnboundedReceiver<NetworkCommand>) {
    let mut app = App::new(config);
    app.game.session.app_state = AppState::InGame;
    let (tx, rx) = mpsc::unbounded_channel();
    app.channel.cmd_tx = Some(tx);
    app.game.session.set_gat(Some(open_field(40)));
    let player = Entity::new_player(PLAYER_ID, 0, 1, 0, 0, 0, 0, 0, 0, 0, 5, 5, 0);
    app.game.world.entities.set_player_id(PLAYER_ID);
    app.game.world.entities.insert(player);
    (app, rx)
}

pub(super) fn sent_packets(rx: &mut mpsc::UnboundedReceiver<NetworkCommand>) -> Vec<Vec<u8>> {
    let mut packets = Vec::new();
    while let Ok(command) = rx.try_recv() {
        if let NetworkCommand::SendPacket(bytes) = command {
            packets.push(bytes);
        }
    }
    packets
}

fn player_moving_to(app: &App) -> Option<(u16, u16)> {
    let player = app.game.world.entities.player().unwrap();
    player
        .movement
        .is_moving()
        .then(|| player.movement.destination())
        .flatten()
}

fn player_position(app: &App) -> (f32, f32) {
    app.game
        .world
        .entities
        .player()
        .unwrap()
        .movement
        .position()
}

fn now(app: &App) -> f32 {
    app.start_time.elapsed().as_secs_f32()
}

#[test]
fn ground_click_walks_before_server_ack() {
    let (mut app, mut rx) = in_game(Config::default());

    app.handle_left_click_at(Some((15, 5)));

    assert_eq!(player_moving_to(&app), Some((15, 5)));
    assert!(app.game.walk_prediction.is_active());
    assert_eq!(
        sent_packets(&mut rx),
        vec![build_request_move_packet(15, 5)]
    );
}

#[test]
fn ground_click_without_prediction_waits_for_server() {
    let mut coupled = Config::default();
    coupled.custom.latency_coupled_walk = true;
    let mut disabled = Config::default();
    disabled.custom.walk_prediction.enabled = false;

    for config in [coupled, disabled] {
        let (mut app, mut rx) = in_game(config);

        app.handle_left_click_at(Some((15, 5)));

        assert_eq!(player_moving_to(&app), None);
        assert!(!app.game.walk_prediction.is_active());
        assert_eq!(
            sent_packets(&mut rx),
            vec![build_request_move_packet(15, 5)]
        );
    }
}

#[test]
fn player_move_without_prediction_keeps_old_correction() {
    let (mut app, _rx) = in_game(Config::default());
    app.game
        .world
        .entities
        .player_mut()
        .unwrap()
        .movement
        .set_position(7.0, 5.0);
    assert!(!app.game.walk_prediction.is_active());

    app.handle_player_moved(5, 5, 15, 5, 0);

    let player = app.game.world.entities.player().unwrap();
    assert_eq!(player.movement.cell_position(), (5, 5));
    assert!((player.movement.position().0 - 7.0).abs() < 1e-3);
    assert_eq!(player.movement.destination(), Some((15, 5)));
    assert!(player.movement.is_moving());
}

#[test]
fn map_change_resets_prediction() {
    let (mut app, _rx) = in_game(Config::default());
    app.handle_left_click_at(Some((15, 5)));
    assert!(app.game.walk_prediction.is_active());

    app.handle_map_changed("prontera".to_string(), 20, 20);

    assert!(!app.game.walk_prediction.is_active());
}

#[test]
fn attack_click_resets_prediction() {
    let (mut app, _rx) = in_game(Config::default());
    let monster = Entity::new(
        MONSTER_ID,
        EntityType::Monster,
        1002,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        20,
        5,
        0,
        150,
    );
    app.game.world.entities.insert(monster);
    app.handle_left_click_at(Some((15, 5)));
    assert!(app.game.walk_prediction.is_active());

    app.game.hover.hovered_entity_id = Some(MONSTER_ID);
    app.handle_left_click_at(Some((20, 5)));

    assert!(!app.game.walk_prediction.is_active());
}

#[test]
fn player_move_ack_does_not_pull_back() {
    let (mut app, _rx) = in_game(Config::default());
    app.handle_left_click_at(Some((15, 5)));
    app.update_movement(0.1, now(&app) + 0.1);
    let before = player_position(&app);
    assert!(
        before.0 > 5.3,
        "predicted body should have left the cell: {before:?}"
    );

    app.handle_player_moved(5, 5, 15, 5, 0);

    let after = player_position(&app);
    assert!(
        (after.0 - before.0).abs() < 1e-4 && (after.1 - before.1).abs() < 1e-4,
        "ack moved the body from {before:?} to {after:?}"
    );
    assert_eq!(player_moving_to(&app), Some((15, 5)));
    app.update_movement(0.1, now(&app) + 5.0);
    assert_eq!(
        app.game
            .world
            .entities
            .player()
            .unwrap()
            .movement
            .cell_position(),
        (15, 5)
    );
}

#[test]
fn stop_move_resets_prediction() {
    let (mut app, _rx) = in_game(Config::default());
    app.handle_left_click_at(Some((15, 5)));
    assert!(app.game.walk_prediction.is_active());

    app.handle_entity_stop_move(PLAYER_ID, 7, 5);

    assert!(!app.game.walk_prediction.is_active());
    let player = app.game.world.entities.player().unwrap();
    assert!(!player.movement.is_moving());
    assert_eq!(player.movement.cell_position(), (7, 5));
}

#[test]
fn redirect_without_path_falls_back_to_shadow_cell() {
    let (mut app, _rx) = in_game(Config::default());
    let blocked = (20u16, 5u16);
    let mut gat = open_field(40);
    gat.cells[blocked.1 as usize * 40 + blocked.0 as usize].cell_flags = 0;
    app.game.session.set_gat(Some(gat));
    app.handle_left_click_at(Some((15, 5)));
    app.update_movement(0.1, now(&app) + 0.5);
    app.handle_player_moved(5, 5, 15, 5, 0);
    assert!(player_position(&app).0 > 6.0);

    app.apply_reconcile(Reconcile::Redirect { dest: blocked }, now(&app));

    let player = app.game.world.entities.player().unwrap();
    assert_eq!(player.movement.cell_position(), (5, 5));
    assert_eq!(
        player.movement.cell_position(),
        app.game.walk_prediction.shadow_cell()
    );
    assert!(!player.movement.is_moving());
}

fn in_game_with_char_id() -> (App, mpsc::UnboundedReceiver<NetworkCommand>) {
    let (mut app, rx) = in_game(Config::default());
    app.game.world.entities.set_player_wire_id(CHAR_ID);
    (app, rx)
}

pub(super) fn insert_monster(app: &mut App, x: u16, y: u16) {
    let monster = Entity::new(
        MONSTER_ID,
        EntityType::Monster,
        1002,
        0,
        0,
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
    );
    app.game.world.entities.insert(monster);
}

fn chebyshev(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

fn schedule_hit_on(app: &mut App, entity_id: u32) {
    app.game
        .world
        .entities
        .get_mut(entity_id)
        .unwrap()
        .scheduled_hits
        .push(ScheduledHit::single(10, None, false));
    app.process_scheduled_hits();
}

#[test]
fn stop_move_by_char_id_stops_local_player() {
    let (mut app, _rx) = in_game_with_char_id();
    app.handle_left_click_at(Some((20, 5)));
    assert!(app.game.walk_prediction.is_active());

    app.handle_entity_stop_move(CHAR_ID, 7, 5);

    assert!(!app.game.walk_prediction.is_active());
    let player = app.game.world.entities.player().unwrap();
    assert!(!player.movement.is_moving());
    assert_eq!(player.movement.cell_position(), (7, 5));
}

#[test]
fn stop_move_then_new_click_does_not_snap_back() {
    let (mut app, _rx) = in_game_with_char_id();
    app.handle_left_click_at(Some((20, 5)));
    app.handle_player_moved(5, 5, 20, 5, 0);
    app.update_movement(0.5, now(&app) + 0.5);
    assert!(
        player_position(&app).0 > 8.0,
        "player should have walked past the hit cell: {:?}",
        player_position(&app)
    );

    app.handle_entity_stop_move(CHAR_ID, 6, 5);
    app.handle_left_click_at(Some((5, 15)));
    let before_ack = player_position(&app);
    app.handle_player_moved(6, 5, 5, 15, 0);

    let after_ack = player_position(&app);
    assert!(
        chebyshev(before_ack, (6.0, 5.0)) <= 2.0,
        "player was {before_ack:?} when the server believed (6, 5)"
    );
    assert!(
        chebyshev(before_ack, after_ack) <= 2.0,
        "ack snapped the player from {before_ack:?} to {after_ack:?}"
    );
    assert_eq!(player_moving_to(&app), Some((5, 15)));
}

#[test]
fn stop_move_of_other_entity_keeps_prediction() {
    let (mut app, _rx) = in_game_with_char_id();
    insert_monster(&mut app, 20, 5);
    app.handle_left_click_at(Some((15, 5)));

    app.handle_entity_stop_move(MONSTER_ID, 21, 5);

    assert!(app.game.walk_prediction.is_active());
    assert_eq!(player_moving_to(&app), Some((15, 5)));
}

#[test]
fn stop_move_by_account_id_still_stops_player() {
    let (mut app, _rx) = in_game(Config::default());
    app.handle_left_click_at(Some((15, 5)));
    assert!(app.game.walk_prediction.is_active());

    app.handle_entity_stop_move(PLAYER_ID, 7, 5);

    assert!(!app.game.walk_prediction.is_active());
    assert!(
        !app.game
            .world
            .entities
            .player()
            .unwrap()
            .movement
            .is_moving()
    );
}

#[test]
fn relocate_by_char_id_moves_local_player() {
    let (mut app, _rx) = in_game_with_char_id();
    app.handle_left_click_at(Some((15, 5)));
    assert!(app.game.walk_prediction.is_active());

    app.handle_entity_relocate(CHAR_ID, 30, 12);

    assert!(!app.game.walk_prediction.is_active());
    assert_eq!(
        app.game
            .world
            .entities
            .player()
            .unwrap()
            .movement
            .cell_position(),
        (30, 12)
    );
}

#[test]
fn hit_on_moving_player_does_not_stop_walk() {
    let (mut app, _rx) = in_game_with_char_id();
    app.handle_left_click_at(Some((15, 5)));
    assert!(app.game.walk_prediction.is_active());

    schedule_hit_on(&mut app, PLAYER_ID);

    assert_eq!(player_moving_to(&app), Some((15, 5)));
    assert_ne!(
        app.game.world.entities.player().unwrap().state(),
        EntityState::Hurt
    );
}

#[test]
fn hit_on_standing_player_still_plays_hurt() {
    let (mut app, _rx) = in_game_with_char_id();

    schedule_hit_on(&mut app, PLAYER_ID);

    assert_eq!(
        app.game.world.entities.player().unwrap().state(),
        EntityState::Hurt
    );
}

#[test]
fn hit_on_moving_monster_still_flinches() {
    let (mut app, _rx) = in_game_with_char_id();
    insert_monster(&mut app, 20, 5);
    let path = try_move_to(app.game.session.walk_grid.as_ref().unwrap(), 20, 5, 25, 5)
        .unwrap()
        .path;
    let start = now(&app);
    app.game
        .world
        .entities
        .get_mut(MONSTER_ID)
        .unwrap()
        .movement
        .start_move(path, start);
    assert!(
        app.game
            .world
            .entities
            .get(MONSTER_ID)
            .unwrap()
            .movement
            .is_moving()
    );

    schedule_hit_on(&mut app, MONSTER_ID);

    let monster = app.game.world.entities.get(MONSTER_ID).unwrap();
    assert!(!monster.movement.is_moving());
    assert_eq!(monster.state(), EntityState::Hurt);
}
