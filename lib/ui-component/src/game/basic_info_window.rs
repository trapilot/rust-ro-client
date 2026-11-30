use crate::helper::jx1_hud::{
    self, HP_BG, HP_FILL, SP_BG, SP_FILL, TEXT_DIM, TEXT_GOLD, TEXT_WARN, bar_fraction,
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
        let weight_text = format!("W {}/{}", inventory.weight / 10, inventory.max_weight / 10);
        let color = if jx1_hud::is_overweight(inventory.weight, inventory.max_weight) {
            TEXT_WARN
        } else {
            TEXT_DIM
        };
        ui.text_right(COLUMN_RIGHT, footer_baseline, &weight_text, color);

        let zeny_text = format!("Zeny {}", format_zeny(inventory.zeny));
        let zeny_right =
            COLUMN_RIGHT - ui.atlas.measure_text(&weight_text) - ui.atlas.measure_text("  ");
        ui.text_right(zeny_right, footer_baseline, &zeny_text, TEXT_DIM);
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
            vec![GameEvent::ToggleStatusWindow]
        } else {
            Vec::new()
        }
    }
}

fn format_zeny(value: i32) -> String {
    if value < 0 {
        return format!("-{}", format_zeny(-value));
    }
    let s = value.to_string();
    let mut result = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(ch);
    }
    result.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helper::jx1_hud::TEXT_WARN;
    use ragnarok_game::data_table::DataTable;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::draw::{self, TextureRef};
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::{TestFrame, atlas, test_frame};

    const IN_PORTRAIT: (f32, f32) = (44.0, 44.0);
    const IN_FRAME_ONLY: (f32, f32) = (200.0, 70.0);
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
    fn clicking_the_portrait_toggles_the_status_window_once() {
        let built = click(&mut BasicInfoWindow::new(), IN_PORTRAIT);
        assert!(
            matches!(built.events.as_slice(), [GameEvent::ToggleStatusWindow]),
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

    /// Colors of the `W x/y` and zeny pieces of the footer, each looked up by
    /// its glyphs and position. `None` when that text was not drawn there.
    fn footer_colors(
        weight: i32,
        max_weight: i32,
        weight_text: &str,
    ) -> (Option<[f32; 4]>, Option<[f32; 4]>) {
        let mut character = Character::new();
        character.inventory.zeny = 1_234_567;
        character.inventory.weight = weight;
        character.inventory.max_weight = max_weight;
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        let mut ui = test_frame(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        BasicInfoWindow::new().build(&mut ui, &mut build_ctx);

        let baseline = FOOTER_TOP + atlas().ascent;
        let color_of =
            |text: &str, x: f32| {
                let (expected, _) = draw::text_vertices(text, x, baseline, TEXT_DIM, atlas());
                ui.draw_calls
                    .iter()
                    .filter(|call| matches!(call.texture, TextureRef::FontAtlas))
                    .find(|call| {
                        call.vertices.len() == expected.len()
                            && call.vertices.iter().zip(&expected).all(|(a, b)| {
                                a.position == b.position && a.tex_coord == b.tex_coord
                            })
                    })
                    .map(|call| call.vertices[0].color)
            };

        // Where the two pieces sit when laid out as one right-aligned line.
        let zeny_text = "Zeny 1,234,567";
        let line = format!("{zeny_text}  {weight_text}");
        let zeny_x = COLUMN_RIGHT - atlas().measure_text(&line);
        let weight_x = COLUMN_RIGHT - atlas().measure_text(weight_text);
        (color_of(weight_text, weight_x), color_of(zeny_text, zeny_x))
    }

    #[test]
    fn the_weight_text_warns_from_half_weight_and_zeny_stays_dim() {
        assert_eq!(
            footer_colors(6000, 10000, "W 600/1000"),
            (Some(TEXT_WARN), Some(TEXT_DIM))
        );
    }

    #[test]
    fn the_whole_footer_is_dim_below_half_weight() {
        assert_eq!(
            footer_colors(4000, 10000, "W 400/1000"),
            (Some(TEXT_DIM), Some(TEXT_DIM))
        );
    }

    #[test]
    fn the_warning_uses_the_unrounded_weight_not_the_displayed_one() {
        // Shown as 500/1000, but 5000 is still under half of 10009.
        assert_eq!(
            footer_colors(5000, 10009, "W 500/1000"),
            (Some(TEXT_DIM), Some(TEXT_DIM))
        );
    }
}
