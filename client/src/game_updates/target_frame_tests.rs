use crate::App;
use crate::config::Config;
use crate::events::lifecycle::SessionChange;
use models::enums::EnumWithMaskValueU16;
use models::enums::cell::CellType;
use models::enums::skill_enums::SkillEnum;
use ragnarok_formats::gat::{GatCell, GatFile};
use ragnarok_game::app_state::AppState;
use ragnarok_game::cursor::PendingSkillTarget;
use ragnarok_game::entity::{Entity, EntityState, EntityType};
use ragnarok_game::mob_info::MobStatus;
use ragnarok_network::session::Session;
use ragnarok_network::{NetworkCommand, build_req_mob_status_packet};
use tokio::sync::mpsc;

const PACKETVER: u32 = 20111102;
const PLAYER_ID: u32 = 150_000;
const MOB_A: u32 = 90_001;
const MOB_B: u32 = 90_002;
const NPC: u32 = 90_003;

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

fn frame_app() -> (App, mpsc::UnboundedReceiver<NetworkCommand>) {
    let mut app = App::new(Config::default());
    let (tx, rx) = mpsc::unbounded_channel();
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
    let entities = &mut app.game.world.entities;
    entities.insert(entity(PLAYER_ID, EntityType::Player, (50, 50)));
    entities.insert(entity(MOB_A, EntityType::Monster, (51, 50)));
    entities.insert(entity(MOB_B, EntityType::Monster, (50, 51)));
    entities.insert(entity(NPC, EntityType::Npc, (52, 50)));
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

fn request(gid: u32) -> Vec<u8> {
    build_req_mob_status_packet(gid, PACKETVER)
}

#[test]
fn retarget_monster_sends_request_once() {
    let (mut app, mut rx) = frame_app();

    app.retarget(MOB_A);

    assert_eq!(drain(&mut rx), vec![request(MOB_A)]);
    assert_eq!(app.game.combat.target_frame_gid, Some(MOB_A));
}

#[test]
fn retarget_same_monster_no_resend() {
    let (mut app, mut rx) = frame_app();

    app.retarget(MOB_A);
    drain(&mut rx);
    app.retarget(MOB_A);

    assert!(drain(&mut rx).is_empty());
    assert_eq!(app.game.combat.target_frame_gid, Some(MOB_A));
}

#[test]
fn retarget_switch_sends_new_request() {
    let (mut app, mut rx) = frame_app();

    app.retarget(MOB_A);
    app.retarget(MOB_B);

    assert_eq!(drain(&mut rx), vec![request(MOB_A), request(MOB_B)]);
    assert_eq!(app.game.combat.target_frame_gid, Some(MOB_B));
}

#[test]
fn retarget_non_monster_ignored() {
    let (mut app, mut rx) = frame_app();

    app.retarget(NPC);
    assert!(drain(&mut rx).is_empty());
    assert_eq!(app.game.combat.target_frame_gid, None);

    app.retarget(MOB_A);
    drain(&mut rx);
    app.retarget(NPC);
    assert!(drain(&mut rx).is_empty());
    assert_eq!(app.game.combat.target_frame_gid, Some(MOB_A));
}

#[test]
fn target_cleared_when_monster_gone() {
    let (mut app, _rx) = frame_app();
    app.game.combat.target_frame_gid = Some(MOB_A);
    app.update_target_frame();
    assert_eq!(app.game.combat.target_frame_gid, Some(MOB_A));

    app.game.world.entities.remove(MOB_A);
    app.update_target_frame();

    assert_eq!(app.game.combat.target_frame_gid, None);
}

#[test]
fn target_cleared_when_monster_dead() {
    let (mut app, _rx) = frame_app();
    app.game.combat.target_frame_gid = Some(MOB_A);
    app.game
        .world
        .entities
        .get_mut(MOB_A)
        .unwrap()
        .set_state(EntityState::Dead);

    app.update_target_frame();

    assert_eq!(app.game.combat.target_frame_gid, None);
}

#[test]
fn target_cleared_on_map_change() {
    let (mut app, _rx) = frame_app();
    app.game.combat.target_frame_gid = Some(MOB_A);

    app.on_session_change(SessionChange::MapChange);

    assert_eq!(app.game.combat.target_frame_gid, None);
}

#[test]
fn target_cleared_on_logout() {
    let (mut app, _rx) = frame_app();
    app.game.combat.target_frame_gid = Some(MOB_A);

    app.on_session_change(SessionChange::Logout);

    assert_eq!(app.game.combat.target_frame_gid, None);
}

#[test]
fn target_kept_after_stop_attacking() {
    let (mut app, _rx) = frame_app();
    app.game.combat.target_frame_gid = Some(MOB_A);
    app.game.combat.attack_target_id = Some(MOB_A);

    app.stop_attacking();
    app.update_target_frame();

    assert_eq!(app.game.combat.target_frame_gid, Some(MOB_A));
}

#[test]
fn attack_click_sets_target() {
    let (mut app, mut rx) = frame_app();
    app.game.prefs.noctrl_mode = true;

    app.initiate_attack(MOB_A);

    assert_eq!(app.game.combat.target_frame_gid, Some(MOB_A));
    assert!(drain(&mut rx).contains(&request(MOB_A)));
}

#[test]
fn skill_on_monster_sets_target() {
    let (mut app, mut rx) = frame_app();
    app.game.prefs.noshift_mode = true;
    app.game.hover.hovered_entity_id = Some(MOB_A);
    app.game.pending_casts.pending_skill_target = Some(PendingSkillTarget::Entity {
        skill: SkillEnum::MgFirebolt,
        level: 1,
    });

    app.handle_left_click_at(None);

    assert_eq!(app.game.combat.target_frame_gid, Some(MOB_A));
    assert!(drain(&mut rx).contains(&request(MOB_A)));
}

#[test]
fn target_frame_hidden_without_status() {
    let (mut app, _rx) = frame_app();
    app.retarget(MOB_A);
    assert_eq!(app.game.target_frame_view(), None);

    let mob = app.game.world.entities.get_mut(MOB_A).unwrap();
    mob.name = Some("Poring".to_string());
    mob.mob_status = Some(MobStatus {
        level: 12,
        hp: 1234,
        max_hp: 5000,
    });

    let view = app.game.target_frame_view().expect("view with status");
    assert_eq!(view.name.as_deref(), Some("Poring"));
    assert_eq!((view.level, view.hp, view.max_hp), (12, 1234, 5000));
    assert_eq!(view.percent, 24);
}

#[test]
fn target_frame_hidden_when_max_hp_zero() {
    let (mut app, _rx) = frame_app();
    app.retarget(MOB_A);
    app.game.world.entities.get_mut(MOB_A).unwrap().mob_status = Some(MobStatus {
        level: 1,
        hp: 0,
        max_hp: 0,
    });

    assert_eq!(app.game.target_frame_view(), None);
}
