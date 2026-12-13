use crate::helper::CHECKBOX;
use crate::helper::window_chrome::{
    SYS_BASE_OFF_TEX, SYS_BASE_ON_TEX, TITLEBAR_TEX, draw_container, draw_sys_button,
    draw_titlebar, text_color,
};
use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::auto_play::{AutoSkillSlot, MAX_SKILL_SLOTS, SkillMode};
use ragnarok_game::data_table::skill_name_table::format_skill_display_name;
use ragnarok_game::event::GameEvent;
use ragnarok_game::skill::{SkillData, SkillTargetType};
use ragnarok_ui::frame::{UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub const AUTO_PLAY_WINDOW_ID: WidgetId = WidgetId(6600);
const CLOSE_BTN_ID: WidgetId = WidgetId(6601);
const TOGGLE_BTN_ID: WidgetId = WidgetId(6602);
const HP_MINUS_ID: WidgetId = WidgetId(6603);
const HP_PLUS_ID: WidgetId = WidgetId(6604);
const SP_MINUS_ID: WidgetId = WidgetId(6605);
const SP_PLUS_ID: WidgetId = WidgetId(6606);
const RADIUS_MINUS_ID: WidgetId = WidgetId(6607);
const RADIUS_PLUS_ID: WidgetId = WidgetId(6608);
const RESTOCK_CHECK_ID: WidgetId = WidgetId(6609);
const AVOID_CHECK_ID: WidgetId = WidgetId(6610);
const SKILL_CHECK_BASE: u32 = 6620;

const CLOSE_OFF_TEX: &str = ragnarok_resources::ui::basic::SYS_CLOSE_OFF;
const CLOSE_ON_TEX: &str = ragnarok_resources::ui::basic::SYS_CLOSE_ON;

const PCT_STEP: i32 = 5;
const PCT_MIN: i32 = 1;
const PCT_MAX: i32 = 99;
const RADIUS_MIN: i32 = 3;
const RADIUS_MAX: i32 = 30;
const MAX_LISTED_SKILLS: usize = 8;

const WIN_X: f32 = 260.0;
const WIN_Y: f32 = 120.0;
const WIN_W: f32 = 280.0;
const TITLE_H: f32 = 17.0;
const PAD: f32 = 8.0;
const ROW_H: f32 = 22.0;
const BTN_H: f32 = 18.0;
const STEP_BTN_W: f32 = 22.0;
const CHECK_SIZE: f32 = 13.0;
const CLOSE_BTN_SIZE: f32 = 11.0;
const TOGGLE_BTN_W: f32 = 110.0;
const VALUE_X: f32 = 150.0;
const MINUS_X: f32 = 118.0;
const PLUS_X: f32 = 206.0;

const ROW_TOGGLE: usize = 0;
const ROW_HP: usize = 1;
const ROW_SP: usize = 2;
const ROW_RADIUS: usize = 3;
const ROW_RESTOCK: usize = 4;
const ROW_AVOID: usize = 5;
const ROW_POTIONS: usize = 6;
const ROW_SKILL_HEADER: usize = 7;
const ROW_FIRST_SKILL: usize = 8;

const WIN_H: f32 = TITLE_H + PAD * 2.0 + ROW_H * (ROW_FIRST_SKILL + MAX_LISTED_SKILLS) as f32;

fn row_y(y: f32, row: usize) -> f32 {
    y + TITLE_H + PAD + row as f32 * ROW_H
}

fn toggle_rect(x: f32, y: f32) -> Rect {
    Rect::new(x + PAD, row_y(y, ROW_TOGGLE), TOGGLE_BTN_W, BTN_H)
}

fn minus_rect(x: f32, y: f32, row: usize) -> Rect {
    Rect::new(x + MINUS_X, row_y(y, row), STEP_BTN_W, BTN_H)
}

fn plus_rect(x: f32, y: f32, row: usize) -> Rect {
    Rect::new(x + PLUS_X, row_y(y, row), STEP_BTN_W, BTN_H)
}

fn check_rect(x: f32, y: f32, row: usize) -> Rect {
    Rect::new(x + PAD, row_y(y, row) + 2.0, CHECK_SIZE, CHECK_SIZE)
}

fn step(value: i32, delta: i32, min: i32, max: i32) -> i32 {
    (value + delta).clamp(min, max)
}

pub fn eligible_skills(skills: &[SkillData]) -> Vec<&SkillData> {
    skills
        .iter()
        .filter(|s| {
            s.level > 0
                && matches!(
                    s.skill_target_type,
                    SkillTargetType::Target | SkillTargetType::MySelf
                )
        })
        .take(MAX_LISTED_SKILLS)
        .collect()
}

fn slot_for(skill: &SkillData) -> AutoSkillSlot {
    let mode = if skill.skill_target_type == SkillTargetType::MySelf {
        SkillMode::SelfBuff
    } else {
        SkillMode::Attack
    };
    AutoSkillSlot {
        skill_id: skill.skill.id(),
        mode,
        ..AutoSkillSlot::default()
    }
}

#[derive(Default)]
pub struct AutoPlayWindow {
    has_grf_textures: bool,
    open: bool,
}

impl AutoPlayWindow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub fn close(&mut self) {
        self.open = false;
    }
}

impl Window for AutoPlayWindow {
    fn has_grf_textures(&self) -> bool {
        self.has_grf_textures
    }
    fn set_has_grf_textures(&mut self, value: bool) {
        self.has_grf_textures = value;
    }
    fn window_size(&self) -> (f32, f32) {
        (WIN_W, WIN_H)
    }
    fn grf_texture_paths() -> Vec<&'static str> {
        vec![
            TITLEBAR_TEX,
            SYS_BASE_OFF_TEX,
            SYS_BASE_ON_TEX,
            CLOSE_OFF_TEX,
            CLOSE_ON_TEX,
            CHECKBOX.off,
            CHECKBOX.on,
        ]
    }
}

impl InGameWindow for AutoPlayWindow {
    fn wants_escape(&self, _ctx: &BuildCtx) -> bool {
        self.open
    }

    fn on_escape(&mut self, _ctx: &mut BuildCtx) -> Vec<GameEvent> {
        self.close();
        Vec::new()
    }

    fn build(&mut self, ui: &mut UiFrame, ctx: &mut BuildCtx) -> Vec<GameEvent> {
        if !self.open {
            return Vec::new();
        }
        let mut events = Vec::new();
        let mut settings = ctx.auto_play_settings.clone();
        let mut changed = false;

        let prev_grf = ui.has_grf_textures;
        ui.has_grf_textures = self.has_grf_textures;
        let grf = self.has_grf_textures;
        let tc = text_color(grf);

        let win = ui.window_at(AUTO_PLAY_WINDOW_ID, WIN_W, WIN_H, TITLE_H, WIN_X, WIN_Y);
        let (x, y) = (win.x, win.y);
        ui.interact(AUTO_PLAY_WINDOW_ID, Rect::new(x, y, WIN_W, WIN_H));

        draw_titlebar(ui, x, y, WIN_W, TITLE_H, grf);
        ui.text(x + 16.0, y + TITLE_H - 3.0, "Tự động", tc);

        let close_rect = Rect::new(
            x + WIN_W - CLOSE_BTN_SIZE - 3.0,
            y + (TITLE_H - CLOSE_BTN_SIZE) / 2.0,
            CLOSE_BTN_SIZE,
            CLOSE_BTN_SIZE,
        );
        let close_resp = ui.interact(CLOSE_BTN_ID, close_rect);
        if close_resp.hovered() {
            ui.any_interactive_hovered = true;
        }
        draw_sys_button(
            ui,
            close_rect,
            (CLOSE_BTN_SIZE, CLOSE_BTN_SIZE),
            close_resp.hovered(),
            grf,
            CLOSE_ON_TEX,
            CLOSE_OFF_TEX,
            Some('x'),
        );
        if close_resp.clicked() {
            self.close();
            ui.has_grf_textures = prev_grf;
            return events;
        }

        draw_container(ui, x, y + TITLE_H, WIN_W, WIN_H - TITLE_H, grf);

        let enabled = ctx.auto_play_enabled;
        let toggle_label = if enabled {
            "Tắt tự động"
        } else {
            "Bật tự động"
        };
        if ui
            .text_button(TOGGLE_BTN_ID, toggle_rect(x, y), toggle_label)
            .clicked()
        {
            events.push(GameEvent::AutoPlaySetEnabled { enabled: !enabled });
        }

        let stepper = |ui: &mut UiFrame,
                       row: usize,
                       label: &str,
                       value: i32,
                       suffix: &str,
                       ids: (WidgetId, WidgetId),
                       range: (i32, i32),
                       delta: i32|
         -> Option<i32> {
            ui.text(x + PAD, row_y(y, row) + 13.0, label, tc);
            ui.text(
                x + VALUE_X,
                row_y(y, row) + 13.0,
                &format!("{value}{suffix}"),
                tc,
            );
            let mut next = None;
            if ui.text_button(ids.0, minus_rect(x, y, row), "-").clicked() {
                next = Some(step(value, -delta, range.0, range.1));
            }
            if ui.text_button(ids.1, plus_rect(x, y, row), "+").clicked() {
                next = Some(step(value, delta, range.0, range.1));
            }
            next
        };
        let pct_range = (PCT_MIN, PCT_MAX);
        if let Some(v) = stepper(
            ui,
            ROW_HP,
            "Dùng thuốc HP khi dưới",
            i32::from(settings.hp_pct),
            "%",
            (HP_MINUS_ID, HP_PLUS_ID),
            pct_range,
            PCT_STEP,
        ) {
            changed = true;
            settings.hp_pct = v as u8;
        }
        if let Some(v) = stepper(
            ui,
            ROW_SP,
            "Dùng thuốc SP khi dưới",
            i32::from(settings.sp_pct),
            "%",
            (SP_MINUS_ID, SP_PLUS_ID),
            pct_range,
            PCT_STEP,
        ) {
            changed = true;
            settings.sp_pct = v as u8;
        }
        if let Some(v) = stepper(
            ui,
            ROW_RADIUS,
            "Bán kính đánh",
            settings.attack_radius,
            "",
            (RADIUS_MINUS_ID, RADIUS_PLUS_ID),
            (RADIUS_MIN, RADIUS_MAX),
            1,
        ) {
            changed = true;
            settings.attack_radius = v;
        }

        let mut restock = settings.restock.enabled;
        ui.checkbox(
            RESTOCK_CHECK_ID,
            check_rect(x, y, ROW_RESTOCK),
            &mut restock,
            &CHECKBOX,
        );
        ui.text(
            x + PAD + 20.0,
            row_y(y, ROW_RESTOCK) + 13.0,
            "Tự mua thuốc",
            tc,
        );
        if restock != settings.restock.enabled {
            settings.restock.enabled = restock;
            changed = true;
        }
        let mut avoid = settings.avoid_others_monsters;
        ui.checkbox(
            AVOID_CHECK_ID,
            check_rect(x, y, ROW_AVOID),
            &mut avoid,
            &CHECKBOX,
        );
        ui.text(
            x + PAD + 20.0,
            row_y(y, ROW_AVOID) + 13.0,
            "Không tranh quái người khác",
            tc,
        );
        if avoid != settings.avoid_others_monsters {
            settings.avoid_others_monsters = avoid;
            changed = true;
        }

        let items = ctx.character.inventory.all_items();
        let count = |ids: &[u16]| -> i32 {
            items
                .iter()
                .filter(|item| ids.contains(&item.item_id))
                .map(|item| i32::from(item.count))
                .sum()
        };
        ui.text(
            x + PAD,
            row_y(y, ROW_POTIONS) + 13.0,
            &format!(
                "Thuốc HP: {}   Thuốc SP: {}",
                count(&settings.hp_item_ids),
                count(&settings.sp_item_ids)
            ),
            tc,
        );

        ui.text(
            x + PAD,
            row_y(y, ROW_SKILL_HEADER) + 13.0,
            "Kỹ năng dùng khi đánh:",
            tc,
        );
        for (i, skill) in eligible_skills(ctx.character.skills.skills())
            .into_iter()
            .enumerate()
        {
            let row = ROW_FIRST_SKILL + i;
            let skill_id = skill.skill.id();
            let was_checked = settings.skills.iter().any(|slot| slot.skill_id == skill_id);
            let mut checked = was_checked;
            ui.checkbox(
                WidgetId(SKILL_CHECK_BASE + i as u32),
                check_rect(x, y, row),
                &mut checked,
                &CHECKBOX,
            );
            let name = format_skill_display_name(&skill.skill, ctx.data.skill_name.as_ref());
            ui.text(x + PAD + 20.0, row_y(y, row) + 13.0, name, tc);
            if checked == was_checked {
                continue;
            }
            changed = true;
            if !checked {
                settings.skills.retain(|slot| slot.skill_id != skill_id);
            } else if settings.skills.len() < MAX_SKILL_SLOTS {
                settings.skills.push(slot_for(skill));
            }
        }

        if changed {
            events.push(GameEvent::AutoPlayUpdateSettings { settings });
        }
        ui.has_grf_textures = prev_grf;
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use models::enums::skill_enums::SkillEnum;
    use ragnarok_game::auto_play::AutoPlaySettings;
    use ragnarok_game::character::Character;
    use ragnarok_game::data_table::DataTable;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    fn learned(skill: SkillEnum, level: i16, target: SkillTargetType) -> SkillData {
        SkillData {
            skill,
            level,
            selected_level: level,
            sp_cost: 10,
            attack_range: 1,
            upgradable: false,
            skill_target_type: target,
        }
    }

    fn mixed_skills() -> Vec<SkillData> {
        vec![
            learned(SkillEnum::SmBash, 5, SkillTargetType::Target),
            learned(SkillEnum::SmEndure, 1, SkillTargetType::MySelf),
            learned(SkillEnum::WzStormgust, 3, SkillTargetType::Ground),
            learned(SkillEnum::SmSword, 2, SkillTargetType::Passive),
            learned(SkillEnum::SmMagnum, 0, SkillTargetType::Target),
        ]
    }

    fn click(
        settings: &AutoPlaySettings,
        enabled: bool,
        skills: Vec<SkillData>,
        at: Rect,
    ) -> Vec<GameEvent> {
        let mut character = Character::new();
        character.skills.set_skills(skills);
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = at.x + at.w / 2.0;
        ctx.mouse_y = at.y + at.h / 2.0;
        ctx.mouse_clicked = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        build_ctx.auto_play_settings = settings;
        build_ctx.auto_play_enabled = enabled;
        let mut window = AutoPlayWindow::new();
        window.toggle();
        window.build(&mut ui, &mut build_ctx)
    }

    fn updated_settings(events: Vec<GameEvent>) -> AutoPlaySettings {
        match events.as_slice() {
            [GameEvent::AutoPlayUpdateSettings { settings }] => settings.clone(),
            other => panic!("expected one settings update, got {other:?}"),
        }
    }

    #[test]
    fn auto_play_window_toggle_emits_event() {
        let settings = AutoPlaySettings::default();
        let rect = toggle_rect(WIN_X, WIN_Y);
        let turn_on = click(&settings, false, Vec::new(), rect);
        assert!(
            matches!(
                turn_on.as_slice(),
                [GameEvent::AutoPlaySetEnabled { enabled: true }]
            ),
            "{turn_on:?}"
        );
        let turn_off = click(&settings, true, Vec::new(), rect);
        assert!(
            matches!(
                turn_off.as_slice(),
                [GameEvent::AutoPlaySetEnabled { enabled: false }]
            ),
            "{turn_off:?}"
        );
    }

    #[test]
    fn auto_play_window_threshold_clamps() {
        let with_hp = |hp_pct: u8| AutoPlaySettings {
            hp_pct,
            ..AutoPlaySettings::default()
        };
        let plus = plus_rect(WIN_X, WIN_Y, ROW_HP);
        let minus = minus_rect(WIN_X, WIN_Y, ROW_HP);
        assert_eq!(
            updated_settings(click(&with_hp(99), false, Vec::new(), plus)).hp_pct,
            99
        );
        assert_eq!(
            updated_settings(click(&with_hp(1), false, Vec::new(), minus)).hp_pct,
            1
        );
        assert_eq!(
            updated_settings(click(&with_hp(50), false, Vec::new(), plus)).hp_pct,
            55
        );

        let sp_plus = plus_rect(WIN_X, WIN_Y, ROW_SP);
        let sp_high = AutoPlaySettings {
            sp_pct: 99,
            ..AutoPlaySettings::default()
        };
        assert_eq!(
            updated_settings(click(&sp_high, false, Vec::new(), sp_plus)).sp_pct,
            99
        );

        let radius_minus = minus_rect(WIN_X, WIN_Y, ROW_RADIUS);
        let radius_low = AutoPlaySettings {
            attack_radius: 3,
            ..AutoPlaySettings::default()
        };
        assert_eq!(
            updated_settings(click(&radius_low, false, Vec::new(), radius_minus)).attack_radius,
            3
        );
        let radius_plus = plus_rect(WIN_X, WIN_Y, ROW_RADIUS);
        let radius_high = AutoPlaySettings {
            attack_radius: 30,
            ..AutoPlaySettings::default()
        };
        assert_eq!(
            updated_settings(click(&radius_high, false, Vec::new(), radius_plus)).attack_radius,
            30
        );
    }

    #[test]
    fn auto_play_window_lists_eligible_skills() {
        let skills = mixed_skills();
        let listed: Vec<_> = eligible_skills(&skills).iter().map(|s| s.skill).collect();
        assert_eq!(listed, vec![SkillEnum::SmBash, SkillEnum::SmEndure]);

        let settings = AutoPlaySettings::default();
        let first = click(
            &settings,
            false,
            mixed_skills(),
            check_rect(WIN_X, WIN_Y, ROW_FIRST_SKILL),
        );
        let picked = updated_settings(first).skills;
        assert_eq!(picked.len(), 1);
        assert_eq!(
            (picked[0].skill_id, picked[0].mode),
            (SkillEnum::SmBash.id(), SkillMode::Attack)
        );

        let second = click(
            &settings,
            false,
            mixed_skills(),
            check_rect(WIN_X, WIN_Y, ROW_FIRST_SKILL + 1),
        );
        let picked = updated_settings(second).skills;
        assert_eq!(
            (picked[0].skill_id, picked[0].mode),
            (SkillEnum::SmEndure.id(), SkillMode::SelfBuff)
        );

        let third_row = click(
            &settings,
            false,
            mixed_skills(),
            check_rect(WIN_X, WIN_Y, ROW_FIRST_SKILL + 2),
        );
        assert!(third_row.is_empty(), "{third_row:?}");
    }

    #[test]
    fn auto_play_window_unchecking_removes_slot_and_caps_at_six() {
        let bash = || vec![learned(SkillEnum::SmBash, 5, SkillTargetType::Target)];
        let with_slot = AutoPlaySettings {
            skills: vec![slot_for(&bash()[0])],
            ..AutoPlaySettings::default()
        };
        let events = click(
            &with_slot,
            false,
            mixed_skills(),
            check_rect(WIN_X, WIN_Y, ROW_FIRST_SKILL),
        );
        assert!(updated_settings(events).skills.is_empty());

        let full = AutoPlaySettings {
            skills: (100..100 + MAX_SKILL_SLOTS as u32)
                .map(|skill_id| AutoSkillSlot {
                    skill_id,
                    ..AutoSkillSlot::default()
                })
                .collect(),
            ..AutoPlaySettings::default()
        };
        let events = click(
            &full,
            false,
            bash(),
            check_rect(WIN_X, WIN_Y, ROW_FIRST_SKILL),
        );
        assert_eq!(updated_settings(events).skills.len(), MAX_SKILL_SLOTS);
    }
}
