use crate::helper::jx1_hud::{TEXT, TEXT_DIM, TEXT_GOLD, draw_panel, draw_portrait, hud_button};
use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::character::{Character, job_class_name};
use ragnarok_game::event::GameEvent;
use ragnarok_renderer::font_atlas::FontAtlas;
use ragnarok_ui::frame::{UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub const CHARACTER_INFO_WINDOW_ID: WidgetId = WidgetId(6400);
const CLOSE_ID: WidgetId = WidgetId(6401);
const RAISE_STR_ID: WidgetId = WidgetId(6402);
const RAISE_AGI_ID: WidgetId = WidgetId(6403);
const RAISE_VIT_ID: WidgetId = WidgetId(6404);
const RAISE_INT_ID: WidgetId = WidgetId(6405);
const RAISE_DEX_ID: WidgetId = WidgetId(6406);
const RAISE_LUK_ID: WidgetId = WidgetId(6407);
const EQUIPMENT_ID: WidgetId = WidgetId(6408);
const SKILLS_ID: WidgetId = WidgetId(6409);

const STAT_ID_STR: u16 = 13;
const STAT_ID_AGI: u16 = 14;
const STAT_ID_VIT: u16 = 15;
const STAT_ID_INT: u16 = 16;
const STAT_ID_DEX: u16 = 17;
const STAT_ID_LUK: u16 = 18;

const WIN_W: f32 = 360.0;
const WIN_H: f32 = 300.0;
const DEFAULT_X: f32 = 60.0;
const DEFAULT_Y: f32 = 140.0;
const TITLE_H: f32 = 20.0;
const SMALL_BUTTON: f32 = 16.0;

const LEFT_X: f32 = 12.0;
const LEFT_COLUMN_W: f32 = 108.0;
const CONTENT_TOP: f32 = 30.0;
const PORTRAIT_SIZE: f32 = 96.0;
const IDENTITY_TOP: f32 = 130.0;
const LINE_H: f32 = 17.0;

const ATTR_X: f32 = 124.0;
const ATTR_VALUE_X: f32 = 164.0;
const ATTR_RAISE_X: f32 = 250.0;
const ATTR_COST_X: f32 = 276.0;
const ATTR_TOP: f32 = 50.0;
const ATTR_ROW_H: f32 = 20.0;

const COMBAT_TOP: f32 = 190.0;
const COMBAT_COLUMN_X: [f32; 2] = [LEFT_X, 192.0];
const COMBAT_VALUE_OFF: f32 = 64.0;

const BUTTON_W: f32 = 90.0;
const BUTTON_H: f32 = 20.0;
const BUTTON_TOP: f32 = 272.0;
const EQUIPMENT_X: f32 = 164.0;
const SKILLS_X: f32 = 262.0;

struct Attribute {
    label: &'static str,
    base: u8,
    bonus: i16,
    cost: u16,
    status_id: u16,
    raise_id: WidgetId,
}

fn attributes(c: &Character) -> [Attribute; 6] {
    let attribute = |label, base, bonus, cost, status_id, raise_id| Attribute {
        label,
        base,
        bonus,
        cost,
        status_id,
        raise_id,
    };
    [
        attribute(
            "STR",
            c.str,
            c.str_bonus,
            c.str_cost,
            STAT_ID_STR,
            RAISE_STR_ID,
        ),
        attribute(
            "AGI",
            c.agi,
            c.agi_bonus,
            c.agi_cost,
            STAT_ID_AGI,
            RAISE_AGI_ID,
        ),
        attribute(
            "VIT",
            c.vit,
            c.vit_bonus,
            c.vit_cost,
            STAT_ID_VIT,
            RAISE_VIT_ID,
        ),
        attribute(
            "INT",
            c.int,
            c.int_bonus,
            c.int_cost,
            STAT_ID_INT,
            RAISE_INT_ID,
        ),
        attribute(
            "DEX",
            c.dex,
            c.dex_bonus,
            c.dex_cost,
            STAT_ID_DEX,
            RAISE_DEX_ID,
        ),
        attribute(
            "LUK",
            c.luk,
            c.luk_bonus,
            c.luk_cost,
            STAT_ID_LUK,
            RAISE_LUK_ID,
        ),
    ]
}

/// The JX1-style character sheet.
pub struct CharacterInfoWindow {
    pub has_grf_textures: bool,
    open: bool,
}

impl Default for CharacterInfoWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl CharacterInfoWindow {
    pub fn new() -> Self {
        Self {
            has_grf_textures: false,
            open: false,
        }
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    fn draw_identity(ui: &mut UiFrame, x: f32, y: f32, character: &Character, job_class: u16) {
        let portrait = Rect::new(x + LEFT_X, y + CONTENT_TOP, PORTRAIT_SIZE, PORTRAIT_SIZE);
        draw_portrait(ui, portrait, &character.name);

        let base_level = format!("Lv {}", character.base_level);
        let job_level = format!("Job Lv {}", character.job_level);
        let lines = [
            (character.name.as_str(), TEXT_GOLD),
            (job_class_name(job_class), TEXT),
            (base_level.as_str(), TEXT),
            (job_level.as_str(), TEXT),
        ];
        for (i, (text, color)) in lines.into_iter().enumerate() {
            let baseline = y + IDENTITY_TOP + i as f32 * LINE_H + ui.atlas.ascent;
            let text = clip_to_left_column(text, ui.atlas);
            ui.text(x + LEFT_X, baseline.round(), text, color);
        }
    }

    fn draw_attributes(ui: &mut UiFrame, x: f32, y: f32, character: &Character) -> Vec<GameEvent> {
        let mut events = Vec::new();
        let header_baseline = y + CONTENT_TOP + ui.atlas.ascent;
        ui.text(x + ATTR_X, header_baseline.round(), "Attributes", TEXT_GOLD);

        let text_off = (ATTR_ROW_H - ui.atlas.line_height) * 0.5 + ui.atlas.ascent;
        for (i, attr) in attributes(character).into_iter().enumerate() {
            let top = y + ATTR_TOP + i as f32 * ATTR_ROW_H;
            let baseline = (top + text_off).round();
            ui.text(x + ATTR_X, baseline, attr.label, TEXT);
            let value = attribute_value(attr.base, attr.bonus);
            ui.text(x + ATTR_VALUE_X, baseline, &value, TEXT);
            if attr.cost > 0 && u32::from(attr.cost) <= character.status_point {
                let r = Rect::new(
                    x + ATTR_RAISE_X,
                    top + (ATTR_ROW_H - SMALL_BUTTON) * 0.5,
                    SMALL_BUTTON,
                    SMALL_BUTTON,
                );
                if hud_button(ui, attr.raise_id, r, "+").clicked() {
                    events.push(GameEvent::RequestStatChange {
                        status_id: attr.status_id,
                        amount: 1,
                    });
                }
            }
            ui.text(x + ATTR_COST_X, baseline, &attr.cost.to_string(), TEXT_DIM);
        }

        let points_baseline = y + ATTR_TOP + 6.0 * ATTR_ROW_H + text_off;
        let points = format!("Points {}", character.status_point);
        ui.text(x + ATTR_X, points_baseline.round(), &points, TEXT);
        events
    }

    fn draw_combat_stats(ui: &mut UiFrame, x: f32, y: f32, character: &Character) {
        let lines = combat_lines(character);
        for (column, column_x) in lines.chunks(4).zip(COMBAT_COLUMN_X) {
            for (i, (label, value)) in column.iter().enumerate() {
                let baseline = (y + COMBAT_TOP + i as f32 * LINE_H + ui.atlas.ascent).round();
                ui.text(x + column_x, baseline, label, TEXT_DIM);
                ui.text(x + column_x + COMBAT_VALUE_OFF, baseline, value, TEXT);
            }
        }
    }
}

fn fmt_signed(v: i32) -> String {
    if v >= 0 {
        format!("+ {v}")
    } else {
        format!("- {}", -v)
    }
}

/// The derived stats as the Status window computes them, left column first.
pub fn combat_lines(c: &Character) -> [(&'static str, String); 8] {
    let pair = |first: i32, second: i32| format!("{first} {}", fmt_signed(second));
    let aspd = (200.0 - c.aspd as f32 / 10.0).max(0.0).floor() as i32;
    [
        ("Atk", pair(c.atk1, c.atk2)),
        ("Matk", pair(c.matk2, c.matk1)),
        ("Hit", c.hit.to_string()),
        ("Critical", c.critical.to_string()),
        ("Def", pair(c.def1, c.def2)),
        ("Mdef", pair(c.mdef1, c.mdef2)),
        ("Flee", pair(c.flee1, c.flee2)),
        ("Aspd", aspd.to_string()),
    ]
}

fn attribute_value(base: u8, bonus: i16) -> String {
    if bonus == 0 {
        base.to_string()
    } else {
        format!("{base} {}", fmt_signed(bonus.into()))
    }
}

/// The longest prefix of `text` that stays out of the attribute column.
fn clip_to_left_column<'a>(text: &'a str, atlas: &FontAtlas) -> &'a str {
    let mut clipped = text;
    while atlas.measure_text(clipped) > LEFT_COLUMN_W {
        let mut chars = clipped.chars();
        chars.next_back();
        clipped = chars.as_str();
    }
    clipped
}

impl Window for CharacterInfoWindow {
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
        Vec::new()
    }
}

impl InGameWindow for CharacterInfoWindow {
    fn wants_escape(&self, _ctx: &BuildCtx) -> bool {
        self.open
    }

    fn on_escape(&mut self, _ctx: &mut BuildCtx) -> Vec<GameEvent> {
        self.open = false;
        Vec::new()
    }

    fn build(&mut self, ui: &mut UiFrame, ctx: &mut BuildCtx) -> Vec<GameEvent> {
        if !self.open {
            return Vec::new();
        }
        let character = &*ctx.character;
        let win = ui.window_at(
            CHARACTER_INFO_WINDOW_ID,
            WIN_W,
            WIN_H,
            TITLE_H,
            DEFAULT_X,
            DEFAULT_Y,
        );
        let (x, y) = (win.x, win.y);
        ui.interact(CHARACTER_INFO_WINDOW_ID, win);

        draw_panel(ui, win);
        let title_baseline = y + (TITLE_H - ui.atlas.line_height) * 0.5 + ui.atlas.ascent;
        ui.text(x + LEFT_X, title_baseline.round(), "Character", TEXT_GOLD);
        let close = Rect::new(
            x + WIN_W - SMALL_BUTTON - 2.0,
            y + (TITLE_H - SMALL_BUTTON) * 0.5,
            SMALL_BUTTON,
            SMALL_BUTTON,
        );
        if hud_button(ui, CLOSE_ID, close, "x").clicked() {
            self.open = false;
            return Vec::new();
        }

        Self::draw_identity(ui, x, y, character, ctx.job_class);
        let mut events = Self::draw_attributes(ui, x, y, character);
        Self::draw_combat_stats(ui, x, y, character);

        let equipment = Rect::new(x + EQUIPMENT_X, y + BUTTON_TOP, BUTTON_W, BUTTON_H);
        if hud_button(ui, EQUIPMENT_ID, equipment, "Equipment").clicked() {
            events.push(GameEvent::ToggleEquipment);
        }
        let skills = Rect::new(x + SKILLS_X, y + BUTTON_TOP, BUTTON_W, BUTTON_H);
        if hud_button(ui, SKILLS_ID, skills, "Skills").clicked() {
            events.push(GameEvent::ToggleSkills);
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ragnarok_game::data_table::DataTable;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::{TestFrame, atlas};
    use std::collections::HashMap;

    // Click points relative to the window's top-left corner.
    const CLOSE: (f32, f32) = (350.0, 10.0);
    const RAISE_X: f32 = 258.0;
    const FIRST_ROW_Y: f32 = 60.0;
    const ROW_H: f32 = 20.0;
    const EQUIPMENT: (f32, f32) = (209.0, 282.0);
    const SKILLS: (f32, f32) = (307.0, 282.0);
    const BODY: (f32, f32) = (60.0, 230.0);

    struct Built {
        events: Vec<GameEvent>,
        pointer_taken: bool,
        over_control: bool,
    }

    fn raise_button(row: usize) -> (f32, f32) {
        (RAISE_X, FIRST_ROW_Y + row as f32 * ROW_H)
    }

    fn opened() -> CharacterInfoWindow {
        let mut win = CharacterInfoWindow::new();
        win.toggle();
        win
    }

    fn click_with(
        win: &mut CharacterInfoWindow,
        character: &mut Character,
        origin: (f32, f32),
        positions: HashMap<u32, [f32; 2]>,
        at: (f32, f32),
    ) -> Built {
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = origin.0 + at.0;
        ctx.mouse_y = origin.1 + at.1;
        ctx.mouse_clicked = true;
        let mut ui = TestFrame::new()
            .positions(positions)
            .build(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(character, &data);
        let events = win.build(&mut ui, &mut build_ctx);
        Built {
            events,
            pointer_taken: ui.any_hovered,
            over_control: ui.any_interactive_hovered,
        }
    }

    fn click(win: &mut CharacterInfoWindow, character: &mut Character, at: (f32, f32)) -> Built {
        click_with(win, character, (DEFAULT_X, DEFAULT_Y), HashMap::new(), at)
    }

    fn with_points() -> Character {
        let mut c = Character::new();
        c.name = "demo_v1".into();
        c.status_point = 5;
        c.str_cost = 2;
        c.agi_cost = 6;
        c.vit_cost = 5;
        c.int_cost = 2;
        c.dex_cost = 2;
        c.luk_cost = 2;
        c
    }

    #[test]
    fn open_is_idempotent() {
        let mut win = CharacterInfoWindow::new();
        win.open();
        assert!(win.is_open());
        win.open();
        assert!(win.is_open());
    }

    #[test]
    fn starts_closed_and_toggle_opens_then_closes_it() {
        let mut win = CharacterInfoWindow::new();
        assert!(!win.is_open());
        win.toggle();
        assert!(win.is_open());
        win.toggle();
        assert!(!win.is_open());
    }

    #[test]
    fn a_closed_window_emits_nothing_and_takes_no_pointer() {
        let mut win = CharacterInfoWindow::new();
        for at in [raise_button(0), EQUIPMENT, SKILLS, BODY] {
            let built = click(&mut win, &mut with_points(), at);
            assert!(built.events.is_empty());
            assert!(!built.pointer_taken);
        }
    }

    #[test]
    fn an_open_window_keeps_a_click_on_its_body_from_the_world() {
        let built = click(&mut opened(), &mut with_points(), BODY);
        assert!(built.events.is_empty());
        assert!(built.pointer_taken);
    }

    #[test]
    fn each_raise_button_requests_one_point_of_its_stat() {
        // AGI (row 1) is too expensive here; it has its own test.
        for (row, expected) in [(0, 13), (2, 15), (3, 16), (4, 17), (5, 18)] {
            let built = click(&mut opened(), &mut with_points(), raise_button(row));
            assert!(
                matches!(
                    built.events.as_slice(),
                    [GameEvent::RequestStatChange { status_id, amount: 1 }]
                        if *status_id == expected
                ),
                "row {row}: {} events",
                built.events.len()
            );
        }
    }

    #[test]
    fn agi_raises_with_status_id_14_once_affordable() {
        let mut character = with_points();
        character.status_point = 6;
        let built = click(&mut opened(), &mut character, raise_button(1));
        assert!(matches!(
            built.events.as_slice(),
            [GameEvent::RequestStatChange {
                status_id: 14,
                amount: 1
            }]
        ));
    }

    #[test]
    fn a_stat_costing_more_than_the_points_left_has_no_raise_button() {
        let built = click(&mut opened(), &mut with_points(), raise_button(1));
        assert!(built.pointer_taken);
        assert!(built.events.is_empty());
        assert!(!built.over_control);
    }

    #[test]
    fn a_stat_without_a_cost_has_no_raise_button() {
        let mut character = with_points();
        character.str_cost = 0;
        let built = click(&mut opened(), &mut character, raise_button(0));
        assert!(built.pointer_taken);
        assert!(built.events.is_empty());
        assert!(!built.over_control);
    }

    #[test]
    fn the_equipment_button_toggles_equipment() {
        let built = click(&mut opened(), &mut with_points(), EQUIPMENT);
        assert!(matches!(
            built.events.as_slice(),
            [GameEvent::ToggleEquipment]
        ));
    }

    #[test]
    fn the_skills_button_toggles_skills() {
        let built = click(&mut opened(), &mut with_points(), SKILLS);
        assert!(matches!(built.events.as_slice(), [GameEvent::ToggleSkills]));
    }

    #[test]
    fn the_close_button_closes_the_window_without_an_event() {
        let mut win = opened();
        let built = click(&mut win, &mut with_points(), CLOSE);
        assert!(built.events.is_empty());
        assert!(!win.is_open());
    }

    #[test]
    fn the_window_opens_at_its_saved_position() {
        let saved = (300.0, 50.0);
        let positions = HashMap::from([(CHARACTER_INFO_WINDOW_ID.0, [saved.0, saved.1])]);
        let built = click_with(
            &mut opened(),
            &mut with_points(),
            saved,
            positions,
            EQUIPMENT,
        );
        assert!(matches!(
            built.events.as_slice(),
            [GameEvent::ToggleEquipment]
        ));
    }

    #[test]
    fn escape_is_claimed_only_while_open_and_closes_the_window() {
        let mut character = Character::new();
        let data = DataTable::new();
        let mut ctx = BuildCtx::test(&mut character, &data);

        let mut win = CharacterInfoWindow::new();
        assert!(!win.wants_escape(&ctx));
        win.toggle();
        assert!(win.wants_escape(&ctx));
        assert!(win.on_escape(&mut ctx).is_empty());
        assert!(!win.is_open());
    }

    #[test]
    fn combat_lines_use_the_status_window_formulas() {
        let mut c = Character::new();
        c.atk1 = 10;
        c.atk2 = 2;
        c.matk1 = 30;
        c.matk2 = 20;
        c.hit = 40;
        c.critical = 5;
        c.def1 = 6;
        c.def2 = -1;
        c.mdef1 = 7;
        c.mdef2 = 3;
        c.flee1 = 50;
        c.flee2 = 4;
        c.aspd = 155;

        let expected = [
            ("Atk", "10 + 2"),
            ("Matk", "20 + 30"),
            ("Hit", "40"),
            ("Critical", "5"),
            ("Def", "6 - 1"),
            ("Mdef", "7 + 3"),
            ("Flee", "50 + 4"),
            ("Aspd", "184"),
        ]
        .map(|(label, value)| (label, value.to_string()));
        assert_eq!(combat_lines(&c), expected);
    }

    #[test]
    fn a_zero_second_value_is_shown_as_plus_zero() {
        let mut c = Character::new();
        c.atk1 = 3;
        c.atk2 = 0;
        c.aspd = 150;
        let lines = combat_lines(&c);
        assert_eq!(lines[0], ("Atk", "3 + 0".to_string()));
        assert_eq!(lines[7], ("Aspd", "185".to_string()));
    }

    #[test]
    fn aspd_never_goes_below_zero() {
        let mut c = Character::new();
        c.aspd = 2500;
        assert_eq!(combat_lines(&c)[7], ("Aspd", "0".to_string()));
    }

    #[test]
    fn an_attribute_shows_its_bonus_only_when_there_is_one() {
        assert_eq!(attribute_value(10, 0), "10");
        assert_eq!(attribute_value(10, 2), "10 + 2");
        assert_eq!(attribute_value(10, -1), "10 - 1");
    }

    #[test]
    fn text_under_the_portrait_is_clipped_before_the_attribute_column() {
        let long = "WWWWWWWWWWWWWWWWWWWWWWW";
        let clipped = clip_to_left_column(long, atlas());
        assert!(long.starts_with(clipped));
        assert!(!clipped.is_empty());
        assert!(atlas().measure_text(clipped) <= LEFT_COLUMN_W);
        assert_eq!(clip_to_left_column("demo_v1", atlas()), "demo_v1");
    }
}
