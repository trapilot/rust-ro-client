use super::walk_prediction_tests::{MONSTER_ID, PLAYER_ID, in_game, insert_monster, sent_packets};
use crate::App;
use crate::config::Config;
use crate::events::lifecycle::SessionChange;
use ragnarok_game::entity::EntityState;
use ragnarok_game::floor_item::FloorItem;
use ragnarok_network::{
    NetworkCommand, build_action_request_packet, build_cancel_lockon_packet,
    build_request_move_packet,
};
use tokio::sync::mpsc;

const FRAME: f32 = 0.05;
const ATTACK_ONCE: u8 = 0;
const ATTACK_REPEAT: u8 = 7;

fn attack(action: u8) -> Vec<u8> {
    build_action_request_packet(MONSTER_ID, action)
}

fn is_move(packet: &[u8]) -> bool {
    packet[..2] == build_request_move_packet(0, 0)[..2]
}

fn move_count(packets: &[Vec<u8>]) -> usize {
    packets.iter().filter(|p| is_move(p)).count()
}

fn run_frames(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.check_pending_attack(FRAME);
    }
}

fn set_player_state(app: &mut App, state: EntityState) {
    app.game
        .world
        .entities
        .player_mut()
        .unwrap()
        .set_state(state);
}

fn in_game_with_ctrl_lock_off() -> (App, mpsc::UnboundedReceiver<NetworkCommand>) {
    let (mut app, rx) = in_game(Config::default());
    app.game.prefs.noctrl_mode = false;
    (app, rx)
}

fn attack_started(
    monster: (u16, u16),
    locked: bool,
) -> (App, mpsc::UnboundedReceiver<NetworkCommand>) {
    let (mut app, mut rx) = in_game_with_ctrl_lock_off();
    insert_monster(&mut app, monster.0, monster.1);
    app.input.ctrl_pressed = locked;
    app.input.left_mouse_down = true;
    app.initiate_attack(MONSTER_ID);
    sent_packets(&mut rx);
    (app, rx)
}

#[test]
fn click_attack_far_target_sends_attack_not_move() {
    let (mut app, mut rx) = in_game_with_ctrl_lock_off();
    insert_monster(&mut app, 15, 5);

    app.initiate_attack(MONSTER_ID);

    assert_eq!(sent_packets(&mut rx), vec![attack(ATTACK_ONCE)]);
}

#[test]
fn locked_attack_sends_attack_repeat() {
    let (mut app, mut rx) = in_game_with_ctrl_lock_off();
    insert_monster(&mut app, 15, 5);
    app.input.ctrl_pressed = true;

    app.initiate_attack(MONSTER_ID);

    assert_eq!(sent_packets(&mut rx), vec![attack(ATTACK_REPEAT)]);
}

#[test]
fn pending_attack_never_sends_moves() {
    let (mut app, mut rx) = attack_started((15, 5), false);

    run_frames(&mut app, 60);

    assert_eq!(move_count(&sent_packets(&mut rx)), 0);
}

#[test]
fn mouse_release_does_not_cancel_single_attack() {
    let (mut app, mut rx) = attack_started((6, 5), false);
    app.input.left_mouse_down = false;

    run_frames(&mut app, 1);

    assert!(!sent_packets(&mut rx).contains(&build_cancel_lockon_packet()));
    assert_eq!(app.game.combat.attack_target_id, None);
}

#[test]
fn locked_attack_resend_watchdog() {
    for busy in [EntityState::Moving, EntityState::Attacking] {
        let (mut app, mut rx) = attack_started((6, 5), true);
        set_player_state(&mut app, busy);
        run_frames(&mut app, 40);
        assert_eq!(sent_packets(&mut rx), Vec::<Vec<u8>>::new(), "{busy:?}");
    }

    let (mut app, mut rx) = attack_started((6, 5), true);
    set_player_state(&mut app, EntityState::Standing);
    run_frames(&mut app, 21);
    assert_eq!(sent_packets(&mut rx), vec![attack(ATTACK_REPEAT)]);
}

#[test]
fn held_attack_resends_only_when_standing() {
    let (mut app, mut rx) = attack_started((6, 5), false);
    set_player_state(&mut app, EntityState::Standing);
    run_frames(&mut app, 15);
    assert_eq!(
        sent_packets(&mut rx),
        vec![attack(ATTACK_ONCE), attack(ATTACK_ONCE)]
    );

    let (mut app, mut rx) = attack_started((6, 5), false);
    set_player_state(&mut app, EntityState::Moving);
    run_frames(&mut app, 15);
    assert_eq!(sent_packets(&mut rx), Vec::<Vec<u8>>::new());
}

#[test]
fn locked_attack_cancel_is_sent_on_stop() {
    let (mut app, mut rx) = attack_started((6, 5), true);

    app.stop_attacking();

    assert_eq!(sent_packets(&mut rx), vec![build_cancel_lockon_packet()]);
}

#[test]
fn attack_failure_for_distance_stops_without_retry() {
    let (mut app, mut rx) = attack_started((15, 5), false);

    app.handle_attack_failed_for_distance(MONSTER_ID, 16, 5, 6, 5, 2);

    assert_eq!(
        app.game
            .world
            .entities
            .get(MONSTER_ID)
            .unwrap()
            .movement
            .cell_position(),
        (16, 5)
    );
    assert_eq!(
        app.game
            .world
            .entities
            .player()
            .unwrap()
            .movement
            .cell_position(),
        (6, 5)
    );
    assert_eq!(app.game.combat.attack_range, 2);
    assert_eq!(app.game.combat.attack_target_id, None);
    assert!(!app.game.combat.attack_request_sent);
    assert_eq!(sent_packets(&mut rx), Vec::<Vec<u8>>::new());
}

fn floor_item_at(id: u32, x: i16, y: i16) -> FloorItem {
    FloorItem {
        id,
        item_id: 501,
        is_identified: true,
        x,
        y,
        sub_x: 0,
        sub_y: 0,
        count: 1,
        name: String::new(),
        resource_name: None,
        drop_time: 0.0,
        is_falling: false,
        initial_y: 0.0,
    }
}

#[test]
fn pickup_move_sent_once_until_ack() {
    let (mut app, mut rx) = in_game(Config::default());
    app.game
        .world
        .floor_items
        .insert(7, floor_item_at(7, 10, 5));
    app.game.pending_casts.pending_pickup_item_id = Some(7);

    for _ in 0..30 {
        app.check_pending_pickup();
    }
    assert_eq!(
        sent_packets(&mut rx),
        vec![build_request_move_packet(10, 5)]
    );

    app.game.combat.pending_move.as_mut().unwrap().sent_at -= 1.5;
    app.check_pending_pickup();
    assert_eq!(
        sent_packets(&mut rx),
        vec![build_request_move_packet(10, 5)]
    );
}

#[test]
fn request_move_dedupes_until_ack() {
    let (mut app, mut rx) = in_game(Config::default());

    assert!(app.request_move(15, 5));
    assert!(app.request_move(15, 5));
    assert_eq!(
        sent_packets(&mut rx),
        vec![build_request_move_packet(15, 5)]
    );

    assert!(app.request_move(16, 5));
    assert_eq!(
        sent_packets(&mut rx),
        vec![build_request_move_packet(16, 5)]
    );

    app.handle_player_moved(5, 5, 16, 5, 0);
    assert!(app.request_move(16, 5));
    assert_eq!(
        sent_packets(&mut rx),
        vec![build_request_move_packet(16, 5)]
    );
}

#[test]
fn pending_move_cleared_on_stop_and_map_change() {
    let (mut app, _rx) = in_game(Config::default());

    app.request_move(15, 5);
    assert!(app.game.combat.pending_move.is_some());
    app.handle_entity_stop_move(PLAYER_ID, 5, 5);
    assert_eq!(app.game.combat.pending_move, None);

    app.request_move(15, 5);
    app.on_session_change(SessionChange::MapChange);
    assert_eq!(app.game.combat.pending_move, None);
}

#[test]
fn skill_chase_move_sent_once_until_ack() {
    let (mut app, mut rx) = in_game(Config::default());

    for _ in 0..30 {
        app.try_move_toward(30, 5, 5, 5, 3);
    }

    assert_eq!(move_count(&sent_packets(&mut rx)), 1);
}

#[test]
fn walk_grid_follows_gat_lifecycle() {
    let (mut app, _rx) = in_game(Config::default());
    assert!(app.game.session.gat.is_some());
    assert!(app.game.session.walk_grid.is_some());

    app.on_session_change(SessionChange::Logout);

    assert!(app.game.session.gat.is_none());
    assert!(app.game.session.walk_grid.is_none());
}

#[test]
fn walk_grid_follows_map_cell_changes() {
    let (mut app, _rx) = in_game(Config::default());
    let grid = |app: &App| {
        app.game
            .session
            .walk_grid
            .as_ref()
            .unwrap()
            .is_walkable(9, 5)
    };
    assert!(grid(&app));

    app.handle_map_cell_changed(9, 5, 1);

    assert!(!grid(&app));
}
