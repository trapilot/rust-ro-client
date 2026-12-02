use crate::helper::colors::RED;
use crate::helper::jx1_hud::{
    self, HP_BG, HP_FILL, SP_BG, SP_FILL, TEXT_DIM, TEXT_GOLD, bar_fraction,
};
use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::character::{Character, job_class_name};
use ragnarok_game::event::GameEvent;
use ragnarok_ui::frame::{UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub const BASIC_INFO_WINDOW_ID: WidgetId = WidgetId(1400);
const PORTRAIT_ID: WidgetId = WidgetId(1401);

const FRAME: Rect = Rect {
    x: 8.0,
    y: 8.0,
    w: 260.0,
    h: 80.0,
};
const PORTRAIT: Rect = Rect {
    x: 16.0,
    y: 16.0,
    w: 56.0,
    h: 56.0,
};
const BADGE_CX: f32 = 20.0;
const BADGE_CY: f32 = 68.0;
const BADGE_RADIUS: f32 = 11.0;

const COLUMN_X: f32 = 80.0;
const COLUMN_RIGHT: f32 = 260.0;
const NAME_TOP: f32 = 14.0;
const HP_TOP: f32 = 32.0;
const SP_TOP: f32 = 48.0;
const FOOTER_TOP: f32 = 66.0;
const BAR_H: f32 = 12.0;

const SHADOW_DRAIN_SPEED: f32 = 3.0;
const SHADOW_ALPHA: f32 = 0.45;
const NO_BG: [f32; 4] = [0.0; 4];

pub const BASIC_INFO_FRAME_BOTTOM: f32 = FRAME.y + FRAME.h;
const NAME_CLASS_GAP: f32 = 8.0;
const ELLIPSIS: &str = "...";

#[derive(Debug, Clone, PartialEq)]
struct TextRow {
    text: String,
    x: f32,
    color: [f32; 4],
}

fn text_rows(_name: &str, _class: &str, _measure: impl Fn(&str) -> f32) -> Vec<TextRow> {
    todo!()
}

/// The player frame anchored to the top-left corner.
pub struct BasicInfoWindow {
    pub has_grf_textures: bool,
    hidden: bool,
    hp_shadow: f32,
    sp_shadow: f32,
}

impl Default for BasicInfoWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl BasicInfoWindow {
    pub fn new() -> Self {
        Self {
            has_grf_textures: false,
            hidden: false,
            hp_shadow: 1.0,
            sp_shadow: 1.0,
        }
    }

    pub fn toggle(&mut self) {
        self.hidden = !self.hidden;
    }

    fn update_shadow(shadow: &mut f32, current: f32, delta: f32) {
        if *shadow > current {
            *shadow -= (*shadow - current) * delta * SHADOW_DRAIN_SPEED;
            if (*shadow - current).abs() < 0.001 {
                *shadow = current;
            }
        } else {
            *shadow = current;
        }
    }

    /// A bar with the recently lost amount still showing, dimmed, behind the fill.
    fn draw_gauge(
        ui: &mut UiFrame,
        top: f32,
        (current, max): (u64, u64),
        shadow: &mut f32,
        fill: [f32; 4],
        bg: [f32; 4],
    ) {
        let fraction = bar_fraction(current, max);
        Self::update_shadow(shadow, fraction, ui.elapsed_secs);

        let r = Rect::new(COLUMN_X, top, COLUMN_RIGHT - COLUMN_X, BAR_H);
        let shadow_color = [fill[0], fill[1], fill[2], SHADOW_ALPHA];
        jx1_hud::draw_bar(ui, r, *shadow, shadow_color, bg, None);
        let label = format!("{current}/{max}");
        jx1_hud::draw_bar(ui, r, fraction, fill, NO_BG, Some(&label));
    }

    fn draw_text_rows(ui: &mut UiFrame, character: &Character, job_class: u16) {
        let name = if character.name.is_empty() {
            "Unknown"
        } else {
            &character.name
        };
        let name_baseline = NAME_TOP + ui.atlas.ascent;
        ui.text(COLUMN_X, name_baseline, name, TEXT_GOLD);
        ui.text_right(
            COLUMN_RIGHT,
            name_baseline,
            job_class_name(job_class),
            TEXT_DIM,
        );

        let footer_baseline = FOOTER_TOP + ui.atlas.ascent;
        let job_level = format!("Job Lv {}", character.job_level);
        ui.text(COLUMN_X, footer_baseline, &job_level, TEXT_DIM);
        let inventory = &character.inventory;
        let weight = format!("W {}/{}", inventory.weight / 10, inventory.max_weight / 10);
        ui.text_right(
            COLUMN_RIGHT,
            footer_baseline,
            &weight,
            weight_color(inventory.weight, inventory.max_weight),
        );
        let zeny = format!("Zeny {}  ", format_zeny(inventory.zeny));
        let weight_x = COLUMN_RIGHT - ui.atlas.measure_text(&weight);
        ui.text_right(weight_x, footer_baseline, &zeny, TEXT_DIM);
    }
}

impl Window for BasicInfoWindow {
    fn has_grf_textures(&self) -> bool {
        self.has_grf_textures
    }
    fn set_has_grf_textures(&mut self, value: bool) {
        self.has_grf_textures = value;
    }
    fn grf_texture_paths() -> Vec<&'static str> {
        Vec::new()
    }
}

impl InGameWindow for BasicInfoWindow {
    fn build(&mut self, ui: &mut UiFrame, ctx: &mut BuildCtx) -> Vec<GameEvent> {
        if self.hidden {
            return Vec::new();
        }
        let character = &*ctx.character;

        // Joins the z-order without being draggable, so a window moved over the
        // frame takes the pointer from it.
        ui.window_fixed(BASIC_INFO_WINDOW_ID, FRAME.w, FRAME.h, FRAME.x, FRAME.y);
        ui.interact(BASIC_INFO_WINDOW_ID, FRAME);
        let portrait = ui.interact(PORTRAIT_ID, PORTRAIT);
        if portrait.hovered() {
            ui.any_interactive_hovered = true;
        }

        jx1_hud::draw_panel(ui, FRAME);
        jx1_hud::draw_portrait(ui, PORTRAIT, &character.name);
        let base_level = character.base_level.to_string();
        jx1_hud::draw_badge(ui, BADGE_CX, BADGE_CY, BADGE_RADIUS, &base_level);

        Self::draw_text_rows(ui, character, ctx.job_class);
        Self::draw_gauge(
            ui,
            HP_TOP,
            (character.hp.into(), character.max_hp.into()),
            &mut self.hp_shadow,
            HP_FILL,
            HP_BG,
        );
        Self::draw_gauge(
            ui,
            SP_TOP,
            (character.sp.into(), character.max_sp.into()),
            &mut self.sp_shadow,
            SP_FILL,
            SP_BG,
        );

        if portrait.clicked() {
            vec![GameEvent::ToggleCharacterInfo]
        } else {
            Vec::new()
        }
    }
}

/// Red from half of the maximum weight.
fn weight_color(weight: i32, max_weight: i32) -> [f32; 4] {
    if max_weight > 0 && i64::from(weight) * 2 >= i64::from(max_weight) {
        RED
    } else {
        TEXT_DIM
    }
}

fn format_zeny(value: i32) -> String {
    // `i32::MIN` has no positive `i32` counterpart.
    let s = i64::from(value).unsigned_abs().to_string();
    let mut result = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(ch);
    }
    if value < 0 {
        result.push('-');
    }
    result.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ragnarok_game::data_table::DataTable;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::draw;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::{TestFrame, atlas, test_frame};

    const IN_PORTRAIT: (f32, f32) = (44.0, 44.0);
    const IN_FRAME_ONLY: (f32, f32) = (200.0, 60.0);
    const OUTSIDE: (f32, f32) = (400.0, 300.0);

    struct Built {
        events: Vec<GameEvent>,
        pointer_taken: bool,
    }

    fn click(win: &mut BasicInfoWindow, (x, y): (f32, f32)) -> Built {
        let mut character = Character::new();
        character.name = "demo_v1".into();
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = x;
        ctx.mouse_y = y;
        ctx.mouse_clicked = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        let events = win.build(&mut ui, &mut build_ctx);
        Built {
            events,
            pointer_taken: ui.any_hovered,
        }
    }

    #[test]
    fn clicking_the_portrait_toggles_character_info_once() {
        let built = click(&mut BasicInfoWindow::new(), IN_PORTRAIT);
        assert!(
            matches!(built.events.as_slice(), [GameEvent::ToggleCharacterInfo]),
            "{} events",
            built.events.len()
        );
    }

    #[test]
    fn clicking_the_frame_beside_the_portrait_emits_nothing_and_blocks_the_world() {
        let built = click(&mut BasicInfoWindow::new(), IN_FRAME_ONLY);
        assert!(built.events.is_empty());
        assert!(built.pointer_taken);
    }

    #[test]
    fn clicking_outside_the_frame_leaves_the_pointer_to_the_world() {
        let built = click(&mut BasicInfoWindow::new(), OUTSIDE);
        assert!(built.events.is_empty());
        assert!(!built.pointer_taken);
    }

    #[test]
    fn a_hidden_frame_emits_nothing_and_takes_no_pointer() {
        let mut win = BasicInfoWindow::new();
        win.toggle();
        let built = click(&mut win, IN_PORTRAIT);
        assert!(built.events.is_empty());
        assert!(!built.pointer_taken);
    }

    #[test]
    fn toggling_twice_brings_the_frame_back() {
        let mut win = BasicInfoWindow::new();
        win.toggle();
        win.toggle();
        assert_eq!(click(&mut win, IN_PORTRAIT).events.len(), 1);
    }

    #[test]
    fn a_window_covering_the_portrait_takes_the_click() {
        const COVER: WidgetId = WidgetId(9000);
        let mut win = BasicInfoWindow::new();
        let mut character = Character::new();
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = IN_PORTRAIT.0;
        ctx.mouse_y = IN_PORTRAIT.1;

        {
            let mut ui = test_frame(&mut ctx, &mut state);
            let z_order = ui.get_z_order();
            ui.compute_hovered_window(&z_order);
            let mut build_ctx = BuildCtx::test(&mut character, &data);
            win.build(&mut ui, &mut build_ctx);
            ui.window_fixed(COVER, 100.0, 100.0, 0.0, 0.0);
        }

        ctx.mouse_clicked = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        let z_order = ui.get_z_order();
        ui.compute_hovered_window(&z_order);
        ui.window_fixed(COVER, 100.0, 100.0, 0.0, 0.0);
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        assert!(win.build(&mut ui, &mut build_ctx).is_empty());
    }

    #[test]
    fn hp_shadow_drains_toward_a_lower_hp_instead_of_jumping() {
        let mut win = BasicInfoWindow::new();
        let mut character = Character::new();
        character.hp = 50;
        character.max_hp = 100;
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        let mut ui = TestFrame::new().elapsed(0.1).build(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(&mut character, &data);

        win.build(&mut ui, &mut build_ctx);

        assert!(
            win.hp_shadow > 0.5 && win.hp_shadow < 1.0,
            "shadow {}",
            win.hp_shadow
        );
    }

    #[test]
    fn weight_is_red_from_half_of_the_maximum() {
        assert_eq!(weight_color(500, 1000), RED);
        assert_eq!(weight_color(499, 1000), TEXT_DIM);
    }

    #[test]
    fn weight_without_a_maximum_stays_dim() {
        assert_eq!(weight_color(0, 0), TEXT_DIM);
        assert_eq!(weight_color(10, 0), TEXT_DIM);
    }

    #[test]
    fn weight_color_does_not_overflow_on_huge_weights() {
        assert_eq!(weight_color(i32::MAX, i32::MAX), RED);
    }

    #[test]
    fn zeny_is_grouped_by_thousands_down_to_the_smallest_value() {
        assert_eq!(format_zeny(10000), "10,000");
        assert_eq!(format_zeny(-1234567), "-1,234,567");
        assert_eq!(format_zeny(i32::MIN), "-2,147,483,648");
    }

    fn measure(text: &str) -> f32 {
        text.chars().count() as f32 * 6.0
    }

    fn texts(rows: &[TextRow]) -> Vec<&str> {
        rows.iter().map(|row| row.text.as_str()).collect()
    }

    #[test]
    fn text_rows_hold_only_name_and_class() {
        let rows = text_rows("admin1", "Clown", measure);
        assert_eq!(texts(&rows), ["admin1", "Clown"]);
        for row in &rows {
            assert!(
                !["Zeny", "W ", "Job Lv"]
                    .iter()
                    .any(|banned| row.text.contains(banned)),
                "{}",
                row.text
            );
        }
    }

    #[test]
    fn long_name_is_elided_so_it_never_overlaps_the_class() {
        let rows = text_rows("AVeryLongCharacterName_WithGuild", "Lord Knight", measure);
        assert_eq!(rows.len(), 2);
        let (name, class) = (&rows[0], &rows[1]);
        assert!(name.text.ends_with("..."), "{}", name.text);
        assert!(name.text.len() > 3);
        assert!(name.x + measure(&name.text) + NAME_CLASS_GAP <= class.x);
        assert_eq!(class.text, "Lord Knight");
        assert_eq!(class.x + measure(&class.text), COLUMN_RIGHT);
    }

    #[test]
    fn class_wider_than_half_the_column_is_dropped() {
        let rows = text_rows("admin1", "Lord Knight Of The Long Title", measure);
        assert_eq!(texts(&rows), ["admin1"]);
        let long = text_rows(
            "AVeryLongCharacterName_WithGuild_AndMore",
            "Lord Knight Of The Long Title",
            measure,
        );
        assert_eq!(long.len(), 1);
        assert!(long[0].text.ends_with("..."));
        assert!(long[0].x + measure(&long[0].text) <= COLUMN_RIGHT);
    }

    #[test]
    fn empty_name_shows_unknown() {
        let rows = text_rows("", "Clown", measure);
        assert_eq!(texts(&rows), ["Unknown", "Clown"]);
    }

    type Glyphs = Vec<([f32; 2], [f32; 4])>;

    fn built_text(weight: i32, max_weight: i32) -> Vec<Glyphs> {
        let mut character = Character::new();
        character.inventory.zeny = 12345;
        character.inventory.weight = weight;
        character.inventory.max_weight = max_weight;
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        let mut ui = test_frame(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        BasicInfoWindow::new().build(&mut ui, &mut build_ctx);
        ui.draw_calls
            .iter()
            .map(|call| {
                call.vertices
                    .iter()
                    .map(|v| (v.position, v.color))
                    .collect()
            })
            .collect()
    }

    fn footer_text(right: f32, content: &str, color: [f32; 4]) -> Glyphs {
        let atlas = atlas();
        let x = right - atlas.measure_text(content);
        let (vertices, _) =
            draw::text_vertices(content, x, FOOTER_TOP + atlas.ascent, color, atlas);
        vertices.iter().map(|v| (v.position, v.color)).collect()
    }

    fn assert_footer(drawn: &[Glyphs], weight_text: &str, color: [f32; 4]) {
        let weight_x = COLUMN_RIGHT - atlas().measure_text(weight_text);
        assert!(
            drawn.contains(&footer_text(COLUMN_RIGHT, weight_text, color)),
            "{weight_text} is not drawn at the right edge in {color:?}"
        );
        assert!(
            drawn.contains(&footer_text(weight_x, "Zeny 12,345  ", TEXT_DIM)),
            "zeny is not drawn dim, ending where the weight starts"
        );
    }

    #[test]
    fn a_half_full_inventory_draws_the_weight_in_red_beside_dim_zeny() {
        assert_footer(&built_text(5000, 10000), "W 500/1000", RED);
    }

    #[test]
    fn a_lighter_inventory_draws_the_weight_dim() {
        assert_footer(&built_text(4990, 10000), "W 499/1000", TEXT_DIM);
    }
}
