use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::character::Character;
use ragnarok_game::event::GameEvent;
use ragnarok_renderer::font_atlas::FontAtlas;
use ragnarok_ui::frame::{UiFrame, WidgetId};

pub const CHARACTER_INFO_WINDOW_ID: WidgetId = WidgetId(6400);

const WIN_W: f32 = 360.0;
const WIN_H: f32 = 300.0;
const DEFAULT_X: f32 = 60.0;
const DEFAULT_Y: f32 = 140.0;
const LEFT_COLUMN_W: f32 = 108.0;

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

    pub fn toggle(&mut self) {}

    pub fn is_open(&self) -> bool {
        self.open
    }
}

pub fn combat_lines(_c: &Character) -> [(&'static str, String); 8] {
    todo!()
}

fn attribute_value(_base: u8, _bonus: i16) -> String {
    todo!()
}

fn clip_to_left_column<'a>(_text: &'a str, _atlas: &FontAtlas) -> &'a str {
    todo!()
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
    fn build(&mut self, _ui: &mut UiFrame, _ctx: &mut BuildCtx) -> Vec<GameEvent> {
        Vec::new()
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
        assert!(built.events.is_empty());
        assert!(!built.over_control);
    }

    #[test]
    fn a_stat_without_a_cost_has_no_raise_button() {
        let mut character = with_points();
        character.str_cost = 0;
        let built = click(&mut opened(), &mut character, raise_button(0));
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
