use super::walk_prediction_tests::{PLAYER_ID, in_game, sent_packets};
use crate::App;
use crate::config::Config;
use crate::events::lifecycle::SessionChange;
use crate::game_updates::auto_attack::pick_auto_target;
use ragnarok_game::entity::{Entity, EntityState, EntityType};
use ragnarok_game::keybinding::HotkeyAction;
use ragnarok_network::{
    NetworkCommand, build_action_request_packet, build_cancel_lockon_packet,
    build_request_move_packet,
};
use tokio::sync::mpsc;

const FRAME: f32 = 0.05;
const ATTACK_REPEAT: u8 = 7;
const RADIUS: u16 = 9;
const NEAR: u32 = 2001;
const FAR: u32 = 2002;

type Rx = mpsc::UnboundedReceiver<NetworkCommand>;

fn entity_at(id: u32, kind: EntityType, x: u16, y: u16) -> Entity {
    Entity::new(id, kind, 1002, 0, 0, 0, 0, 0, 0, 0, 0, x, y, 0, 150)
}

fn insert_monster_at(app: &mut App, id: u32, x: u16, y: u16) {
    app.game
        .world
        .entities
        .insert(entity_at(id, EntityType::Monster, x, y));
}

fn attack(id: u32) -> Vec<u8> {
    build_action_request_packet(id, ATTACK_REPEAT)
}

fn run_frames(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update_auto_attack(FRAME);
    }
}

fn auto_on() -> (App, Rx) {
    let (mut app, mut rx) = in_game(Config::default());
    app.toggle_auto_attack();
    sent_packets(&mut rx);
    (app, rx)
}

fn move_player_to(app: &mut App, x: u16, y: u16) {
    app.handle_entity_stop_move(PLAYER_ID, x, y);
}

fn chat_has(app: &App, text: &str) -> bool {
    app.windows
        .chat_window
        .messages
        .iter()
        .any(|m| m.text.contains(text))
}

fn pick(entities: &[Entity], anchor: (u16, u16), player: (u16, u16)) -> Option<u32> {
    pick_auto_target(entities.iter(), anchor, player, RADIUS)
}

#[test]
fn pick_nearest_monster_to_player() {
    let entities = [
        entity_at(FAR, EntityType::Monster, 12, 5),
        entity_at(NEAR, EntityType::Monster, 8, 5),
    ];
    assert_eq!(pick(&entities, (5, 5), (5, 5)), Some(NEAR));
}

#[test]
fn pick_ignores_monster_outside_radius() {
    let entities = [entity_at(NEAR, EntityType::Monster, 15, 5)];
    assert_eq!(pick(&entities, (5, 5), (5, 5)), None);
}

#[test]
fn pick_ignores_dead_fading_pet_player_npc() {
    let mut dead = entity_at(3001, EntityType::Monster, 6, 5);
    dead.set_state(EntityState::Dead);
    let mut fading = entity_at(3002, EntityType::Monster, 7, 5);
    fading.start_vanish_fade();
    let mut pet = entity_at(3003, EntityType::Monster, 8, 5);
    pet.is_pet = true;
    let entities = [
        dead,
        fading,
        pet,
        entity_at(3004, EntityType::Player, 6, 6),
        entity_at(3005, EntityType::Npc, 7, 6),
    ];
    assert_eq!(pick(&entities, (5, 5), (5, 5)), None);
}

#[test]
fn pick_tie_breaks_on_lowest_id() {
    let entities = [
        entity_at(FAR, EntityType::Monster, 5, 8),
        entity_at(NEAR, EntityType::Monster, 8, 5),
    ];
    assert_eq!(pick(&entities, (5, 5), (5, 5)), Some(NEAR));
}

#[test]
fn pick_measures_radius_from_anchor_distance_from_player() {
    let entities = [
        entity_at(NEAR, EntityType::Monster, 6, 5),
        entity_at(FAR, EntityType::Monster, 14, 5),
    ];
    assert_eq!(pick(&entities, (5, 5), (13, 5)), Some(FAR));
}

#[test]
fn alt_f_sets_anchor_at_player_cell() {
    let (mut app, _rx) = in_game(Config::default());

    app.dispatch_action(HotkeyAction::ToggleAutoAttack);

    assert_eq!(app.game.combat.auto_attack_anchor, Some((5, 5)));
    assert!(chat_has(&app, "Auto attack: ON"));
}

#[test]
fn second_toggle_turns_auto_off() {
    let (mut app, _rx) = auto_on();

    app.toggle_auto_attack();

    assert_eq!(app.game.combat.auto_attack_anchor, None);
    assert!(chat_has(&app, "Auto attack: OFF"));
}

#[test]
fn auto_attacks_monster_in_radius_with_repeat() {
    let (mut app, mut rx) = auto_on();
    insert_monster_at(&mut app, NEAR, 8, 5);

    app.update_auto_attack(FRAME);

    assert_eq!(sent_packets(&mut rx), vec![attack(NEAR)]);
    assert_eq!(app.game.combat.attack_target_id, Some(NEAR));
}

#[test]
fn auto_keeps_current_target_without_resend() {
    let (mut app, mut rx) = auto_on();
    insert_monster_at(&mut app, NEAR, 8, 5);
    app.update_auto_attack(FRAME);
    sent_packets(&mut rx);

    run_frames(&mut app, 20);

    assert!(sent_packets(&mut rx).is_empty());
}

#[test]
fn auto_switches_to_next_monster_after_kill() {
    let (mut app, mut rx) = auto_on();
    insert_monster_at(&mut app, NEAR, 8, 5);
    app.update_auto_attack(FRAME);
    insert_monster_at(&mut app, FAR, 9, 5);
    app.game
        .world
        .entities
        .get_mut(NEAR)
        .unwrap()
        .set_state(EntityState::Dead);
    sent_packets(&mut rx);

    run_frames(&mut app, 12);

    let packets = sent_packets(&mut rx);
    assert!(packets.contains(&attack(FAR)));
    assert_eq!(app.game.combat.attack_target_id, Some(FAR));
}

#[test]
fn auto_returns_to_anchor_when_idle() {
    let (mut app, mut rx) = auto_on();
    move_player_to(&mut app, 10, 5);
    sent_packets(&mut rx);

    app.update_auto_attack(FRAME);

    assert_eq!(sent_packets(&mut rx), vec![build_request_move_packet(5, 5)]);
}

#[test]
fn auto_idle_near_anchor_sends_nothing() {
    let (mut app, mut rx) = auto_on();
    move_player_to(&mut app, 7, 5);
    sent_packets(&mut rx);

    run_frames(&mut app, 12);

    assert!(sent_packets(&mut rx).is_empty());
}

#[test]
fn auto_scans_only_every_interval() {
    let (mut app, mut rx) = auto_on();
    app.update_auto_attack(FRAME);
    insert_monster_at(&mut app, NEAR, 8, 5);

    run_frames(&mut app, 5);
    assert!(sent_packets(&mut rx).is_empty());

    run_frames(&mut app, 7);
    assert_eq!(sent_packets(&mut rx), vec![attack(NEAR)]);
}

#[test]
fn auto_turns_off_when_player_dies() {
    let (mut app, mut rx) = auto_on();
    insert_monster_at(&mut app, NEAR, 8, 5);
    app.game
        .world
        .entities
        .player_mut()
        .unwrap()
        .set_state(EntityState::Dead);

    app.update_auto_attack(FRAME);

    assert_eq!(app.game.combat.auto_attack_anchor, None);
    assert!(sent_packets(&mut rx).is_empty());
}

#[test]
fn auto_turns_off_on_map_change() {
    let (mut app, _rx) = auto_on();

    app.on_session_change(SessionChange::MapChange);

    assert_eq!(app.game.combat.auto_attack_anchor, None);
}

#[test]
fn ground_click_pauses_auto_keeps_anchor() {
    let (mut app, mut rx) = auto_on();
    insert_monster_at(&mut app, NEAR, 8, 5);
    app.update_auto_attack(FRAME);
    sent_packets(&mut rx);

    app.input.left_mouse_down = true;
    app.handle_left_click_at(Some((8, 8)));

    let packets = sent_packets(&mut rx);
    assert_eq!(app.game.combat.auto_attack_anchor, Some((5, 5)));
    assert!(app.game.combat.auto_attack_paused);
    assert!(packets.contains(&build_cancel_lockon_packet()));
    assert!(packets.contains(&build_request_move_packet(8, 8)));
    assert!(!packets.contains(&attack(NEAR)));
}

#[test]
fn auto_stays_paused_while_mouse_held() {
    let (mut app, mut rx) = auto_on();
    move_player_to(&mut app, 12, 5);
    insert_monster_at(&mut app, NEAR, 8, 5);
    sent_packets(&mut rx);
    app.input.left_mouse_down = true;

    run_frames(&mut app, 20);

    assert!(app.game.combat.auto_attack_paused);
    assert!(sent_packets(&mut rx).is_empty());
}

#[test]
fn auto_resumes_on_mouse_release_from_same_anchor() {
    let (mut app, mut rx) = auto_on();
    move_player_to(&mut app, 9, 5);
    insert_monster_at(&mut app, NEAR, 8, 5);
    app.input.left_mouse_down = true;
    run_frames(&mut app, 20);
    sent_packets(&mut rx);

    app.input.left_mouse_down = false;
    app.update_auto_attack(FRAME);

    assert_eq!(app.game.combat.auto_attack_anchor, Some((5, 5)));
    assert_eq!(sent_packets(&mut rx), vec![attack(NEAR)]);
}

#[test]
fn auto_resumes_walking_back_when_no_monster_after_release() {
    let (mut app, mut rx) = auto_on();
    move_player_to(&mut app, 9, 5);
    app.input.left_mouse_down = true;
    run_frames(&mut app, 4);
    sent_packets(&mut rx);

    app.input.left_mouse_down = false;
    app.update_auto_attack(FRAME);

    assert_eq!(sent_packets(&mut rx), vec![build_request_move_packet(5, 5)]);
}

#[test]
fn auto_waits_while_sitting() {
    let (mut app, mut rx) = auto_on();
    insert_monster_at(&mut app, NEAR, 8, 5);
    app.game
        .world
        .entities
        .player_mut()
        .unwrap()
        .set_state(EntityState::Sitting);

    run_frames(&mut app, 12);

    assert!(sent_packets(&mut rx).is_empty());
    assert_eq!(app.game.combat.auto_attack_anchor, Some((5, 5)));
}

#[test]
fn auto_drops_target_that_left_radius() {
    let (mut app, mut rx) = auto_on();
    insert_monster_at(&mut app, FAR, 15, 5);
    app.begin_attack(FAR, true);
    insert_monster_at(&mut app, NEAR, 8, 5);
    sent_packets(&mut rx);

    app.update_auto_attack(FRAME);

    let packets = sent_packets(&mut rx);
    assert_eq!(packets, vec![build_cancel_lockon_packet(), attack(NEAR)]);
    assert_eq!(app.game.combat.attack_target_id, Some(NEAR));
}

#[test]
fn auto_anchor_fixed_while_hunting() {
    let (mut app, mut rx) = auto_on();
    move_player_to(&mut app, 10, 5);
    insert_monster_at(&mut app, NEAR, 12, 5);
    sent_packets(&mut rx);

    run_frames(&mut app, 12);

    assert!(sent_packets(&mut rx).contains(&attack(NEAR)));
    assert_eq!(app.game.combat.auto_attack_anchor, Some((5, 5)));
}

#[test]
fn auto_reenable_resets_anchor_and_tried() {
    let (mut app, _rx) = auto_on();
    app.game.combat.auto_loot_tried.insert(NEAR);
    app.game.combat.auto_loot_hold = 1.0;
    app.toggle_auto_attack();
    move_player_to(&mut app, 20, 8);

    app.toggle_auto_attack();

    assert_eq!(app.game.combat.auto_attack_anchor, Some((20, 8)));
    assert!(app.game.combat.auto_loot_tried.is_empty());
    assert_eq!(app.game.combat.auto_loot_hold, 0.0);
}
