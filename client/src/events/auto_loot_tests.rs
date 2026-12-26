use super::walk_prediction_tests::{PLAYER_ID, in_game, sent_packets};
use crate::App;
use crate::config::Config;
use crate::events::lifecycle::SessionChange;
use crate::game_updates::auto_loot::pick_loot_item;
use ragnarok_game::entity::{Entity, EntityState, EntityType};
use ragnarok_game::floor_item::FloorItem;
use ragnarok_game::keybinding::HotkeyAction;
use ragnarok_network::{
    NetworkCommand, build_action_request_packet, build_pickup_item_packet,
    build_request_move_packet,
};
use std::collections::HashSet;
use tokio::sync::mpsc;

const FRAME: f32 = 0.05;
const ATTACK_REPEAT: u8 = 7;
const RADIUS: u16 = 9;
const NEAR: u32 = 3001;
const FAR: u32 = 3002;
const MONSTER_A: u32 = 2001;
const MONSTER_B: u32 = 2002;

type Rx = mpsc::UnboundedReceiver<NetworkCommand>;

fn floor_item_at(id: u32, x: i16, y: i16) -> FloorItem {
    FloorItem {
        id,
        item_id: 501,
        is_identified: true,
        x,
        y,
        sub_x: 8,
        sub_y: 8,
        count: 1,
        name: "Red Potion".to_string(),
        resource_name: None,
        drop_time: 0.0,
        is_falling: false,
        initial_y: 0.0,
    }
}

fn insert_floor_item_at(app: &mut App, id: u32, x: i16, y: i16) {
    app.game
        .world
        .floor_items
        .insert(id, floor_item_at(id, x, y));
}

fn insert_monster_at(app: &mut App, id: u32, x: u16, y: u16) {
    app.game.world.entities.insert(Entity::new(
        id,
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
    ));
}

fn attack(id: u32) -> Vec<u8> {
    build_action_request_packet(id, ATTACK_REPEAT)
}

fn pickup(id: u32) -> Vec<u8> {
    build_pickup_item_packet(id)
}

fn loot_on() -> (App, Rx) {
    let (mut app, mut rx) = in_game(Config::default());
    app.toggle_auto_loot();
    sent_packets(&mut rx);
    (app, rx)
}

fn both_on() -> (App, Rx) {
    let (mut app, mut rx) = in_game(Config::default());
    app.toggle_auto_attack();
    app.toggle_auto_loot();
    sent_packets(&mut rx);
    (app, rx)
}

fn run_both(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update_auto_loot(FRAME);
        app.update_auto_attack(FRAME);
    }
}

fn chat_has(app: &App, text: &str) -> bool {
    app.windows
        .chat_window
        .messages
        .iter()
        .any(|m| m.text.contains(text))
}

fn pick(items: &[FloorItem], center: (u16, u16), player: (u16, u16)) -> Option<u32> {
    pick_loot_item(items.iter(), center, player, RADIUS, &HashSet::new())
}

#[test]
fn loot_pick_nearest_item_to_player() {
    let items = [floor_item_at(FAR, 9, 5), floor_item_at(NEAR, 6, 5)];
    assert_eq!(pick(&items, (5, 5), (5, 5)), Some(NEAR));
}

#[test]
fn loot_pick_ignores_item_outside_radius() {
    let items = [floor_item_at(FAR, 15, 5), floor_item_at(NEAR, 6, 5)];
    assert_eq!(pick(&items, (5, 5), (14, 5)), Some(NEAR));
}

#[test]
fn loot_pick_skips_tried_items() {
    let items = [floor_item_at(NEAR, 6, 5), floor_item_at(FAR, 9, 5)];
    let tried = HashSet::from([NEAR]);
    assert_eq!(
        pick_loot_item(items.iter(), (5, 5), (5, 5), RADIUS, &tried),
        Some(FAR)
    );
}

#[test]
fn loot_pick_tie_breaks_on_lowest_id() {
    let items = [floor_item_at(FAR, 5, 8), floor_item_at(NEAR, 8, 5)];
    assert_eq!(pick(&items, (5, 5), (5, 5)), Some(NEAR));
}

#[test]
fn loot_pick_radius_from_center_distance_from_player() {
    let items = [floor_item_at(NEAR, 6, 5), floor_item_at(FAR, 14, 5)];
    assert_eq!(pick(&items, (5, 5), (13, 5)), Some(FAR));
}

#[test]
fn loot_pick_ignores_negative_coordinates() {
    let items = [floor_item_at(NEAR, -1, 5), floor_item_at(FAR, 3, 5)];
    assert_eq!(pick(&items, (0, 5), (0, 5)), Some(FAR));
}

#[test]
fn alt_x_turns_auto_loot_on() {
    let (mut app, _rx) = in_game(Config::default());

    app.dispatch_action(HotkeyAction::ToggleAutoLoot);

    assert!(app.game.combat.auto_loot_enabled);
    assert!(chat_has(&app, "Auto loot: ON"));
}

#[test]
fn second_toggle_turns_auto_loot_off() {
    let (mut app, _rx) = loot_on();

    app.toggle_auto_loot();

    assert!(!app.game.combat.auto_loot_enabled);
    assert!(chat_has(&app, "Auto loot: OFF"));
}

#[test]
fn auto_loot_picks_adjacent_item() {
    let (mut app, mut rx) = loot_on();
    insert_floor_item_at(&mut app, NEAR, 6, 5);

    app.update_auto_loot(FRAME);

    assert_eq!(sent_packets(&mut rx), vec![pickup(NEAR)]);
    assert!(app.game.combat.auto_loot_tried.contains(&NEAR));
}

#[test]
fn auto_loot_walks_to_far_item() {
    let (mut app, mut rx) = loot_on();
    insert_floor_item_at(&mut app, NEAR, 9, 5);

    app.update_auto_loot(FRAME);

    let packets = sent_packets(&mut rx);
    assert_eq!(app.game.pending_casts.pending_pickup_item_id, Some(NEAR));
    assert!(!packets.contains(&pickup(NEAR)));
    assert!(!packets.is_empty());
}

#[test]
fn auto_loot_does_not_retry_failed_item() {
    let (mut app, mut rx) = loot_on();
    insert_floor_item_at(&mut app, NEAR, 6, 5);
    insert_floor_item_at(&mut app, FAR, 4, 5);
    app.game.combat.auto_loot_tried.insert(NEAR);

    for _ in 0..20 {
        app.update_auto_loot(FRAME);
    }

    assert_eq!(sent_packets(&mut rx), vec![pickup(FAR)]);
}

#[test]
fn auto_loot_waits_while_fighting() {
    let (mut app, mut rx) = loot_on();
    insert_monster_at(&mut app, MONSTER_A, 8, 5);
    app.begin_attack(MONSTER_A, true);
    sent_packets(&mut rx);
    insert_floor_item_at(&mut app, NEAR, 6, 5);

    for _ in 0..7 {
        app.update_auto_loot(FRAME);
    }
    assert!(!sent_packets(&mut rx).contains(&pickup(NEAR)));

    app.stop_attacking();
    for _ in 0..7 {
        app.update_auto_loot(FRAME);
    }
    assert!(sent_packets(&mut rx).contains(&pickup(NEAR)));
}

#[test]
fn auto_loot_paused_while_mouse_held() {
    let (mut app, mut rx) = loot_on();
    insert_floor_item_at(&mut app, NEAR, 6, 5);
    app.input.left_mouse_down = true;

    for _ in 0..7 {
        app.update_auto_loot(FRAME);
    }
    assert!(sent_packets(&mut rx).is_empty());

    app.input.left_mouse_down = false;
    for _ in 0..7 {
        app.update_auto_loot(FRAME);
    }
    assert_eq!(sent_packets(&mut rx), vec![pickup(NEAR)]);
}

#[test]
fn auto_loot_prunes_tried_set() {
    let (mut app, _rx) = loot_on();
    app.game.combat.auto_loot_tried.insert(NEAR);

    app.update_auto_loot(FRAME);

    assert!(app.game.combat.auto_loot_tried.is_empty());
}

#[test]
fn auto_loot_scans_only_every_interval() {
    let (mut app, mut rx) = loot_on();
    app.update_auto_loot(FRAME);
    insert_floor_item_at(&mut app, NEAR, 6, 5);

    for _ in 0..4 {
        app.update_auto_loot(FRAME);
    }
    assert!(sent_packets(&mut rx).is_empty());

    for _ in 0..3 {
        app.update_auto_loot(FRAME);
    }
    assert_eq!(sent_packets(&mut rx), vec![pickup(NEAR)]);
}

fn kill(app: &mut App, id: u32) {
    app.game
        .world
        .entities
        .get_mut(id)
        .unwrap()
        .set_state(EntityState::Dead);
}

#[test]
fn auto_attack_holds_for_loot_after_kill() {
    let (mut app, mut rx) = both_on();
    insert_monster_at(&mut app, MONSTER_A, 8, 5);
    run_both(&mut app, 1);
    insert_monster_at(&mut app, MONSTER_B, 9, 5);
    kill(&mut app, MONSTER_A);
    sent_packets(&mut rx);

    run_both(&mut app, 12);

    assert!(!sent_packets(&mut rx).contains(&attack(MONSTER_B)));
}

#[test]
fn auto_loot_before_next_target() {
    let (mut app, mut rx) = both_on();
    insert_monster_at(&mut app, MONSTER_A, 8, 5);
    run_both(&mut app, 1);
    insert_monster_at(&mut app, MONSTER_B, 9, 5);
    kill(&mut app, MONSTER_A);
    sent_packets(&mut rx);
    run_both(&mut app, 2);
    insert_floor_item_at(&mut app, NEAR, 6, 5);

    run_both(&mut app, 8);
    let during_hold = sent_packets(&mut rx);
    assert!(during_hold.contains(&pickup(NEAR)));
    assert!(!during_hold.contains(&attack(MONSTER_B)));

    app.game.world.floor_items.remove(&NEAR);
    run_both(&mut app, 20);
    assert!(sent_packets(&mut rx).contains(&attack(MONSTER_B)));
}

#[test]
fn auto_attack_skips_while_pickup_pending() {
    let (mut app, mut rx) = both_on();
    app.handle_entity_stop_move(PLAYER_ID, 20, 5);
    sent_packets(&mut rx);
    insert_floor_item_at(&mut app, NEAR, 25, 5);
    app.game.pending_casts.pending_pickup_item_id = Some(NEAR);

    app.update_auto_attack(FRAME);

    assert!(!sent_packets(&mut rx).contains(&build_request_move_packet(5, 5)));
}

#[test]
fn auto_attack_unchanged_without_loot() {
    let (mut app, mut rx) = in_game(Config::default());
    app.toggle_auto_attack();
    insert_monster_at(&mut app, MONSTER_A, 8, 5);
    app.update_auto_attack(FRAME);
    insert_monster_at(&mut app, MONSTER_B, 9, 5);
    kill(&mut app, MONSTER_A);
    sent_packets(&mut rx);

    for _ in 0..12 {
        app.update_auto_attack(FRAME);
    }

    assert!(sent_packets(&mut rx).contains(&attack(MONSTER_B)));
}

#[test]
fn auto_loot_off_on_map_change() {
    let (mut app, _rx) = loot_on();
    app.game.combat.auto_loot_tried.insert(NEAR);

    app.on_session_change(SessionChange::MapChange);

    assert!(!app.game.combat.auto_loot_enabled);
    assert!(app.game.combat.auto_loot_tried.is_empty());
}

#[test]
fn auto_loot_skips_when_dead() {
    let (mut app, mut rx) = loot_on();
    insert_floor_item_at(&mut app, NEAR, 6, 5);
    app.game
        .world
        .entities
        .player_mut()
        .unwrap()
        .set_state(EntityState::Dead);

    for _ in 0..7 {
        app.update_auto_loot(FRAME);
    }
    assert!(sent_packets(&mut rx).is_empty());
    assert!(app.game.combat.auto_loot_enabled);

    app.game
        .world
        .entities
        .player_mut()
        .unwrap()
        .set_state(EntityState::Standing);
    for _ in 0..7 {
        app.update_auto_loot(FRAME);
    }
    assert_eq!(sent_packets(&mut rx), vec![pickup(NEAR)]);
}
