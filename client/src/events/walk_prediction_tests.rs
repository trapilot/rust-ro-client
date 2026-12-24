use crate::App;
use crate::config::Config;
use models::enums::EnumWithMaskValueU16;
use models::enums::cell::CellType;
use ragnarok_formats::gat::{GatCell, GatFile};
use ragnarok_game::app_state::AppState;
use ragnarok_game::entity::{Entity, EntityType};
use ragnarok_game::walk_prediction::Reconcile;
use ragnarok_network::{NetworkCommand, build_request_move_packet};
use tokio::sync::mpsc;

const PLAYER_ID: u32 = 1000;
const MONSTER_ID: u32 = 2000;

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

fn in_game(config: Config) -> (App, mpsc::UnboundedReceiver<NetworkCommand>) {
    let mut app = App::new(config);
    app.game.session.app_state = AppState::InGame;
    let (tx, rx) = mpsc::unbounded_channel();
    app.channel.cmd_tx = Some(tx);
    app.game.session.gat = Some(open_field(40));
    let player = Entity::new_player(PLAYER_ID, 0, 1, 0, 0, 0, 0, 0, 0, 0, 5, 5, 0);
    app.game.world.entities.set_player_id(PLAYER_ID);
    app.game.world.entities.insert(player);
    (app, rx)
}

fn sent_packets(rx: &mut mpsc::UnboundedReceiver<NetworkCommand>) -> Vec<Vec<u8>> {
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
        vec![build_request_move_packet(15, 5, app.active_packetver)]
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
            vec![build_request_move_packet(15, 5, app.active_packetver)]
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
    app.game.session.gat = Some(gat);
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
