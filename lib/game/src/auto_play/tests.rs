use super::*;

const ANCHOR_MAP: &str = "prt_fild08";
const HP_POTION: u16 = 501;
const HP_POTION_2: u16 = 502;
const SP_POTION: u16 = 505;
const RETURN_ITEM: u16 = 602;

fn stocked_inventory() -> Vec<(u16, u16, i32)> {
    vec![
        (10, HP_POTION, 20),
        (11, HP_POTION_2, 20),
        (12, SP_POTION, 20),
    ]
}

fn low_inventory() -> Vec<(u16, u16, i32)> {
    vec![(10, HP_POTION, 2), (12, SP_POTION, 1)]
}

fn view() -> AutoView {
    AutoView {
        player_gid: 1,
        cell: (50, 50),
        map: ANCHOR_MAP.to_string(),
        hp: 100,
        max_hp: 100,
        sp: 100,
        max_sp: 100,
        zeny: 10_000,
        inventory: stocked_inventory(),
        ..AutoView::default()
    }
}

fn monster(gid: u32, x: i32, y: i32) -> AutoMonster {
    AutoMonster {
        gid,
        x,
        y,
        alive: true,
        ..AutoMonster::default()
    }
}

fn view_with(monsters: Vec<AutoMonster>) -> AutoView {
    AutoView { monsters, ..view() }
}

fn started(settings: AutoPlaySettings, view: &AutoView) -> AutoPlay {
    let mut auto = AutoPlay::new(settings);
    auto.set_enabled(true, view);
    auto
}

fn default_started(view: &AutoView) -> AutoPlay {
    started(AutoPlaySettings::default(), view)
}

fn skill(skill: SkillEnum, level: i16, sp_cost: i32, ready: bool) -> AutoSkill {
    AutoSkill {
        skill,
        level,
        sp_cost,
        target_type: SkillTargetType::Target,
        ready,
    }
}

fn slot(skill: SkillEnum, level: i16, mode: SkillMode) -> AutoSkillSlot {
    AutoSkillSlot {
        skill_id: skill.id(),
        level,
        mode,
        ..AutoSkillSlot::default()
    }
}

fn settings_with_slots(slots: Vec<AutoSkillSlot>) -> AutoPlaySettings {
    AutoPlaySettings {
        skills: slots,
        ..AutoPlaySettings::default()
    }
}

fn no_restock() -> AutoPlaySettings {
    let mut settings = AutoPlaySettings::default();
    settings.restock.enabled = false;
    settings
}

fn notifies(actions: &[AutoAction]) -> Vec<&str> {
    actions
        .iter()
        .filter_map(|a| match a {
            AutoAction::Notify { message } => Some(message.as_str()),
            _ => None,
        })
        .collect()
}

fn has_attack(actions: &[AutoAction], target: u32) -> bool {
    actions.contains(&AutoAction::Attack { target })
}

fn shop_npc(x: i32, y: i32) -> AutoNpc {
    AutoNpc {
        gid: 500,
        name: "Tool Dealer#prt1".to_string(),
        x,
        y,
    }
}

fn restock_view() -> AutoView {
    AutoView {
        inventory: low_inventory(),
        npcs: vec![shop_npc(52, 50)],
        ..view()
    }
}

fn shop_list() -> Vec<(u16, i32, i32, u8)> {
    vec![(HP_POTION, 10, 9, 0), (SP_POTION, 7, 6, 0)]
}

fn to_buy_list_stage(auto: &mut AutoPlay, view: &AutoView) {
    let contact = auto.tick(view, 0.0);
    assert!(
        contact.contains(&AutoAction::ContactNpc { npc_id: 500 }),
        "{contact:?}"
    );
    let select = auto.on_deal_type_select(500, 0.1);
    assert_eq!(select, Some(vec![AutoAction::SelectBuy { npc_id: 500 }]));
}

#[test]
fn auto_attacks_nearest_monster_in_radius() {
    let v = view_with(vec![monster(11, 56, 50), monster(10, 53, 50)]);
    let mut auto = default_started(&v);
    assert_eq!(auto.tick(&v, 0.0), vec![AutoAction::Attack { target: 10 }]);
}

#[test]
fn auto_ignores_out_of_radius_and_returns_to_anchor() {
    let anchor_view = view();
    let mut auto = default_started(&anchor_view);
    let v = AutoView {
        cell: (55, 50),
        monsters: vec![monster(10, 62, 50)],
        ..view()
    };
    assert_eq!(
        auto.tick(&v, 0.0),
        vec![AutoAction::MoveTo { x: 50, y: 50 }]
    );
}

#[test]
fn auto_prefers_monster_targeting_player() {
    let mut aggressor = monster(10, 60, 50);
    aggressor.target_gid = Some(1);
    let v = view_with(vec![monster(11, 52, 50), aggressor]);
    let mut auto = default_started(&v);
    assert_eq!(auto.tick(&v, 0.0), vec![AutoAction::Attack { target: 10 }]);
}

#[test]
fn auto_skips_monster_engaged_by_other_player() {
    let mut engaged = monster(10, 53, 50);
    engaged.target_gid = Some(2);
    let mut v = view_with(vec![engaged]);
    v.players = HashSet::from([1, 2]);

    let mut avoiding = default_started(&v);
    assert!(!has_attack(&avoiding.tick(&v, 0.0), 10));

    let mut settings = AutoPlaySettings::default();
    settings.avoid_others_monsters = false;
    let mut sharing = started(settings, &v);
    assert!(has_attack(&sharing.tick(&v, 0.0), 10));
}

#[test]
fn auto_keeps_current_target_while_alive() {
    let first = view_with(vec![monster(10, 56, 50)]);
    let mut auto = default_started(&first);
    assert!(has_attack(&auto.tick(&first, 0.0), 10));

    let mut second = view_with(vec![monster(10, 56, 50), monster(11, 51, 50)]);
    second.current_attack_target = Some(10);
    assert_eq!(auto.tick(&second, 0.2), Vec::new());
}

#[test]
fn auto_blacklists_unreachable_target_after_timeout() {
    let mut v = view_with(vec![monster(10, 52, 50), monster(11, 58, 50)]);
    let mut auto = default_started(&v);
    assert!(has_attack(&auto.tick(&v, 0.0), 10));

    v.current_attack_target = Some(10);
    assert!(has_attack(&auto.tick(&v, 8.0), 11));

    let mut only_old = view_with(vec![monster(10, 52, 50)]);
    assert!(!has_attack(&auto.tick(&only_old, 20.0), 10));

    only_old.current_attack_target = None;
    assert!(has_attack(&auto.tick(&only_old, 38.5), 10));
}

#[test]
fn auto_ignores_dead_and_pet_entities() {
    let mut dead = monster(10, 52, 50);
    dead.alive = false;
    let mut pet = monster(11, 53, 50);
    pet.is_pet = true;
    let v = view_with(vec![dead, pet]);
    let mut auto = default_started(&v);
    assert_eq!(auto.tick(&v, 0.0), Vec::new());
}

#[test]
fn auto_disabled_emits_nothing() {
    let v = view_with(vec![monster(10, 52, 50)]);
    let mut auto = AutoPlay::new(AutoPlaySettings::default());
    assert_eq!(auto.tick(&v, 0.0), Vec::new());
}

#[test]
fn auto_stops_when_player_dies() {
    let v = view_with(vec![monster(10, 52, 50)]);
    let mut auto = default_started(&v);
    let actions = auto.on_player_dead();
    assert_eq!(
        notifies(&actions),
        vec!["Nhân vật đã trọng thương, auto dừng"]
    );
    assert!(actions.contains(&AutoAction::Stopped));
    assert!(!auto.is_enabled());
    assert_eq!(auto.tick(&v, 0.2), Vec::new());
}

#[test]
fn auto_stops_on_map_change_while_farming() {
    let v = view_with(vec![monster(10, 52, 50)]);
    let mut auto = default_started(&v);
    auto.tick(&v, 0.0);
    let actions = auto.on_map_changed("prontera");
    assert_eq!(notifies(&actions), vec!["Đổi bản đồ, auto dừng"]);
    assert!(actions.contains(&AutoAction::Stopped));
    assert!(!auto.is_enabled());
}

#[test]
fn auto_stops_on_manual_move() {
    let v = view_with(vec![monster(10, 52, 50)]);
    let mut auto = default_started(&v);
    let actions = auto.stop_by_manual_input();
    assert_eq!(notifies(&actions), vec!["Auto tắt do thao tác tay"]);
    assert!(actions.contains(&AutoAction::Stopped));
    assert!(!auto.is_enabled());
    assert_eq!(auto.stop_by_manual_input(), Vec::new());
}

#[test]
fn auto_waits_while_casting_except_potions() {
    let mut v = view_with(vec![monster(10, 52, 50)]);
    v.casting = true;
    v.hp = 40;
    let mut auto = default_started(&v);
    assert_eq!(auto.tick(&v, 0.0), vec![AutoAction::UseItem { index: 10 }]);
}

#[test]
fn auto_decides_at_most_every_interval() {
    let v = view_with(vec![monster(10, 52, 50)]);
    let mut auto = default_started(&v);
    assert!(has_attack(&auto.tick(&v, 0.0), 10));
    assert_eq!(auto.tick(&v, 0.1), Vec::new());
}

#[test]
fn auto_uses_hp_potion_below_threshold() {
    let mut v = view();
    v.hp = 40;
    let mut auto = default_started(&v);
    assert_eq!(auto.tick(&v, 0.0), vec![AutoAction::UseItem { index: 10 }]);
}

#[test]
fn auto_hp_potion_threshold_is_strict() {
    let mut v = view();
    v.hp = 50;
    let mut auto = default_started(&v);
    assert_eq!(auto.tick(&v, 0.0), Vec::new());
}

#[test]
fn auto_hp_potion_falls_back_to_next_id() {
    let mut v = view();
    v.hp = 40;
    v.inventory = vec![(11, HP_POTION_2, 20), (12, SP_POTION, 20)];
    let mut auto = started(no_restock(), &v);
    assert_eq!(auto.tick(&v, 0.0), vec![AutoAction::UseItem { index: 11 }]);

    v.inventory = Vec::new();
    assert_eq!(auto.tick(&v, 1.0), Vec::new());
}

#[test]
fn auto_potion_respects_delay() {
    let mut v = view();
    v.hp = 40;
    let mut auto = default_started(&v);
    assert_eq!(auto.tick(&v, 0.0), vec![AutoAction::UseItem { index: 10 }]);
    assert_eq!(auto.tick(&v, 0.4), Vec::new());
    assert_eq!(auto.tick(&v, 0.6), vec![AutoAction::UseItem { index: 10 }]);
}

#[test]
fn auto_uses_sp_potion_independently() {
    let mut v = view();
    v.hp = 40;
    let mut auto = default_started(&v);
    assert_eq!(auto.tick(&v, 0.0), vec![AutoAction::UseItem { index: 10 }]);

    v.sp = 10;
    assert_eq!(auto.tick(&v, 0.2), vec![AutoAction::UseItem { index: 12 }]);

    let mut both = view();
    both.hp = 40;
    both.sp = 10;
    let mut fresh = default_started(&both);
    let actions = fresh.tick(&both, 0.0);
    assert!(actions.contains(&AutoAction::UseItem { index: 10 }));
    assert!(actions.contains(&AutoAction::UseItem { index: 12 }));
}

#[test]
fn auto_potion_ignores_zero_max() {
    let mut v = view();
    v.hp = 0;
    v.max_hp = 0;
    v.sp = 0;
    v.max_sp = 0;
    let mut auto = default_started(&v);
    assert_eq!(auto.tick(&v, 0.0), Vec::new());
}

fn bash_view(sp: u32) -> AutoView {
    let mut v = view_with(vec![monster(10, 52, 50)]);
    v.sp = sp;
    v.skills = vec![skill(SkillEnum::SmBash, 5, 8, true)];
    v
}

#[test]
fn auto_casts_attack_skill_on_target() {
    let v = bash_view(100);
    let mut auto = started(
        settings_with_slots(vec![slot(SkillEnum::SmBash, 0, SkillMode::Attack)]),
        &v,
    );
    assert_eq!(
        auto.tick(&v, 0.0),
        vec![AutoAction::SkillOnTarget {
            skill: SkillEnum::SmBash,
            level: 5,
            target: 10
        }]
    );
}

#[test]
fn auto_skill_respects_sp_reserve() {
    let v = bash_view(25);
    let mut auto = started(
        settings_with_slots(vec![slot(SkillEnum::SmBash, 0, SkillMode::Attack)]),
        &v,
    );
    let actions = auto.tick(&v, 0.0);
    assert!(has_attack(&actions, 10), "{actions:?}");
    assert!(
        !actions
            .iter()
            .any(|a| matches!(a, AutoAction::SkillOnTarget { .. })),
        "{actions:?}"
    );
}

#[test]
fn auto_skill_skips_cooldown() {
    let mut v = bash_view(100);
    v.skills = vec![
        skill(SkillEnum::SmBash, 5, 8, false),
        skill(SkillEnum::SmMagnum, 3, 8, true),
    ];
    let mut auto = started(
        settings_with_slots(vec![
            slot(SkillEnum::SmBash, 0, SkillMode::Attack),
            slot(SkillEnum::SmMagnum, 0, SkillMode::Attack),
        ]),
        &v,
    );
    assert_eq!(
        auto.tick(&v, 0.0),
        vec![AutoAction::SkillOnTarget {
            skill: SkillEnum::SmMagnum,
            level: 3,
            target: 10
        }]
    );
}

#[test]
fn auto_rebuffs_on_interval() {
    let mut v = view();
    v.skills = vec![skill(SkillEnum::SmEndure, 10, 10, true)];
    let mut buff = slot(SkillEnum::SmEndure, 0, SkillMode::SelfBuff);
    buff.interval_secs = 120.0;
    let mut auto = started(settings_with_slots(vec![buff]), &v);
    let cast = vec![AutoAction::SkillOnSelf {
        skill: SkillEnum::SmEndure,
        level: 10,
    }];
    assert_eq!(auto.tick(&v, 0.0), cast);
    assert_eq!(auto.tick(&v, 60.0), Vec::new());
    assert_eq!(auto.tick(&v, 121.0), cast);
}

#[test]
fn auto_skill_level_resolution() {
    let cast_level = |slot_level: i16, learned: bool| {
        let mut v = bash_view(100);
        if !learned {
            v.skills = Vec::new();
        }
        let mut auto = started(
            settings_with_slots(vec![slot(SkillEnum::SmBash, slot_level, SkillMode::Attack)]),
            &v,
        );
        auto.tick(&v, 0.0)
    };
    let on_target = |level: i16| {
        vec![AutoAction::SkillOnTarget {
            skill: SkillEnum::SmBash,
            level,
            target: 10,
        }]
    };
    assert_eq!(cast_level(0, true), on_target(5));
    assert_eq!(cast_level(3, true), on_target(3));
    assert_eq!(cast_level(10, true), on_target(5));
    assert_eq!(
        cast_level(5, false),
        vec![AutoAction::Attack { target: 10 }]
    );
}

#[test]
fn auto_skill_send_throttled() {
    let mut v = bash_view(100);
    v.skills = vec![
        skill(SkillEnum::SmBash, 5, 8, true),
        skill(SkillEnum::SmMagnum, 3, 8, true),
    ];
    let mut auto = started(
        settings_with_slots(vec![
            slot(SkillEnum::SmBash, 0, SkillMode::Attack),
            slot(SkillEnum::SmMagnum, 0, SkillMode::Attack),
        ]),
        &v,
    );
    let casts = |actions: &[AutoAction]| {
        actions
            .iter()
            .filter(|a| matches!(a, AutoAction::SkillOnTarget { .. }))
            .count()
    };
    assert_eq!(casts(&auto.tick(&v, 0.0)), 1);
    assert_eq!(casts(&auto.tick(&v, 0.4)), 0);
    assert_eq!(casts(&auto.tick(&v, 1.0)), 1);
}

#[test]
fn auto_self_heal_skill_before_potion() {
    let mut v = view();
    v.hp = 40;
    v.skills = vec![skill(SkillEnum::AlHeal, 5, 20, true)];
    let mut heal = slot(SkillEnum::AlHeal, 0, SkillMode::SelfHeal);
    heal.hp_pct = 60;
    let mut auto = started(settings_with_slots(vec![heal]), &v);
    assert_eq!(
        auto.tick(&v, 0.0),
        vec![AutoAction::SkillOnSelf {
            skill: SkillEnum::AlHeal,
            level: 5
        }]
    );
}

#[test]
fn restock_walks_to_visible_shop_npc_and_contacts() {
    let mut far = restock_view();
    far.npcs = vec![shop_npc(58, 50)];
    let mut auto = default_started(&far);
    let walk = auto.tick(&far, 0.0);
    assert!(
        walk.contains(&AutoAction::MoveTo { x: 58, y: 50 }),
        "{walk:?}"
    );
    assert!(!walk.contains(&AutoAction::ContactNpc { npc_id: 500 }));

    let mut near = far.clone();
    near.cell = (56, 50);
    let contact = auto.tick(&near, 0.2);
    assert!(
        contact.contains(&AutoAction::ContactNpc { npc_id: 500 }),
        "{contact:?}"
    );
}

#[test]
fn restock_selects_buy_only_when_restocking() {
    let v = restock_view();
    let mut idle = AutoPlay::new(AutoPlaySettings::default());
    idle.set_enabled(true, &stocked_view());
    assert_eq!(idle.on_deal_type_select(500, 0.0), None);

    let mut auto = default_started(&v);
    to_buy_list_stage(&mut auto, &v);
}

fn stocked_view() -> AutoView {
    view()
}

#[test]
fn restock_computes_purchase_within_zeny() {
    let mut v = restock_view();
    v.zeny = 1_000;
    let mut settings = AutoPlaySettings::default();
    settings.restock.keep_zeny = 100;
    let mut auto = started(settings, &v);
    to_buy_list_stage(&mut auto, &v);
    let buy = auto.on_buy_list(0, &shop_list(), &v, 0.2);
    assert_eq!(
        buy,
        Some(vec![AutoAction::Buy {
            items: vec![(98, HP_POTION), (3, SP_POTION)]
        }])
    );
}

#[test]
fn restock_aborts_when_shop_lacks_potions() {
    let v = restock_view();
    let mut auto = default_started(&v);
    to_buy_list_stage(&mut auto, &v);
    let actions = auto.on_buy_list(0, &[(645, 800, 700, 0)], &v, 0.2).unwrap();
    assert!(actions.contains(&AutoAction::CloseShop), "{actions:?}");
    assert_eq!(notifies(&actions).len(), 1);
    assert!(auto.is_enabled());
    let later = auto.tick(&v, 0.4);
    assert!(
        !later.contains(&AutoAction::ContactNpc { npc_id: 500 }),
        "{later:?}"
    );
}

#[test]
fn restock_aborts_when_no_zeny() {
    let mut v = restock_view();
    v.zeny = 5;
    let mut auto = default_started(&v);
    to_buy_list_stage(&mut auto, &v);
    let actions = auto.on_buy_list(0, &shop_list(), &v, 0.2).unwrap();
    assert!(actions.contains(&AutoAction::CloseShop), "{actions:?}");
    assert_eq!(notifies(&actions).len(), 1);
    assert!(!actions.iter().any(|a| matches!(a, AutoAction::Buy { .. })));
}

#[test]
fn restock_handles_buy_result() {
    let v = AutoView {
        monsters: vec![monster(10, 53, 50)],
        ..restock_view()
    };
    let mut done = default_started(&v);
    to_buy_list_stage(&mut done, &v);
    done.on_buy_list(0, &shop_list(), &v, 0.2).unwrap();
    let result = done.on_buy_result(0, 0.3).unwrap();
    assert!(!result.contains(&AutoAction::Stopped));
    assert!(done.is_enabled());
    let farm_view = AutoView {
        inventory: stocked_inventory(),
        ..v.clone()
    };
    assert!(has_attack(&done.tick(&farm_view, 0.5), 10));

    let mut failed = default_started(&v);
    to_buy_list_stage(&mut failed, &v);
    failed.on_buy_list(0, &shop_list(), &v, 0.2).unwrap();
    let result = failed.on_buy_result(1, 0.3).unwrap();
    assert_eq!(notifies(&result).len(), 1);
    let later = failed.tick(&v, 0.5);
    assert!(
        !later.contains(&AutoAction::ContactNpc { npc_id: 500 }),
        "{later:?}"
    );
}

#[test]
fn restock_uses_return_item_then_stops_after_buy() {
    let mut v = AutoView {
        inventory: vec![(10, HP_POTION, 2), (12, SP_POTION, 1), (20, RETURN_ITEM, 1)],
        ..view()
    };
    let mut auto = default_started(&v);
    let used = auto.tick(&v, 0.0);
    assert!(
        used.contains(&AutoAction::UseItem { index: 20 }),
        "{used:?}"
    );

    assert!(
        !auto
            .on_map_changed("prontera")
            .contains(&AutoAction::Stopped)
    );
    assert!(auto.is_enabled());

    v.map = "prontera".to_string();
    v.inventory = low_inventory();
    v.npcs = vec![shop_npc(52, 50)];
    to_buy_list_stage(&mut auto, &v);
    auto.on_buy_list(0, &shop_list(), &v, 0.2).unwrap();
    let result = auto.on_buy_result(0, 0.3).unwrap();
    assert!(result.contains(&AutoAction::Stopped), "{result:?}");
    assert_eq!(
        notifies(&result),
        vec!["Đã mua thuốc. Auto dừng (chưa hỗ trợ tự quay lại bãi)"]
    );
    assert!(!auto.is_enabled());
}

#[test]
fn restock_without_shop_notifies_once() {
    let mut v = view_with(vec![monster(10, 52, 50)]);
    v.inventory = low_inventory();
    let mut auto = default_started(&v);
    let first = auto.tick(&v, 0.0);
    assert!(has_attack(&first, 10));
    let mut notified = notifies(&first).len();
    for step in 1..10 {
        let actions = auto.tick(&v, step as f32 * 0.2);
        notified += notifies(&actions).len();
        assert!(
            !actions
                .iter()
                .any(|a| matches!(a, AutoAction::UseItem { .. }))
        );
    }
    assert_eq!(notified, 1);
}

#[test]
fn restock_times_out_waiting_for_shop() {
    let v = AutoView {
        monsters: vec![monster(10, 53, 50)],
        ..restock_view()
    };
    let mut auto = default_started(&v);
    let contact = auto.tick(&v, 0.0);
    assert!(contact.contains(&AutoAction::ContactNpc { npc_id: 500 }));
    let timeout = auto.tick(&v, 5.2);
    assert_eq!(notifies(&timeout).len(), 1, "{timeout:?}");
    assert!(has_attack(&timeout, 10));
    assert!(auto.is_enabled());
    let later = auto.tick(&v, 5.4);
    assert!(!later.contains(&AutoAction::ContactNpc { npc_id: 500 }));
}

#[test]
fn restock_events_ignored_when_disabled() {
    let v = restock_view();
    let mut auto = default_started(&v);
    to_buy_list_stage(&mut auto, &v);
    auto.set_enabled(false, &v);
    assert_eq!(auto.on_deal_type_select(500, 0.2), None);
    assert_eq!(auto.on_buy_list(0, &shop_list(), &v, 0.2), None);
    assert_eq!(auto.on_buy_result(0, 0.3), None);
}
