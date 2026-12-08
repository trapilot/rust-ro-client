use crate::helper::format::format_thousands;
use crate::helper::hud::{
    self, EXP_BG, EXP_FILL, HP_BG, HP_FILL, SP_BG, SP_FILL, TEXT, TEXT_DIM, TEXT_GOLD, bar_fraction,
};
use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::character::{Character, job_class_name};
use ragnarok_game::event::GameEvent;
use ragnarok_ui::frame::{UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub const BASIC_INFO_WINDOW_ID: WidgetId = WidgetId(1400);
const PORTRAIT_ID: WidgetId = WidgetId(1401);
const EXP_BAR_ID: WidgetId = WidgetId(1402);

const FRAME: Rect = Rect {
    x: 8.0,
    y: 8.0,
    w: 216.0,
    h: 76.0,
};
const PORTRAIT: Rect = Rect {
    x: 14.0,
    y: 14.0,
    w: 46.0,
    h: 46.0,
};
const BADGE_CX: f32 = 18.0;
const BADGE_CY: f32 = 56.0;
const BADGE_RADIUS: f32 = 9.0;

const COLUMN_X: f32 = 66.0;
const COLUMN_RIGHT: f32 = 218.0;
const NAME_TOP: f32 = 12.0;
const HP_TOP: f32 = 27.0;
const SP_TOP: f32 = 39.0;
const STAMINA_TOP: f32 = 51.0;
const BAR_H: f32 = 11.0;
const EXP_TOP: f32 = 67.0;
const EXP_LEFT: f32 = PORTRAIT.x;
const EXP_RIGHT: f32 = COLUMN_RIGHT;
const EXP_H: f32 = BAR_H;

const STAMINA_FILL: [f32; 4] = [0.82, 0.60, 0.12, 1.0];
const STAMINA_BG: [f32; 4] = [0.22, 0.15, 0.03, 0.90];
const PK_LABEL: [f32; 4] = [1.0, 0.25, 0.20, 1.0];
const MODE_LABEL_X: f32 = FRAME.x + FRAME.w + 6.0;
const MODE_LABEL_LINE_H: f32 = 16.0;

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

fn elide(name: &str, max_width: f32, measure: &impl Fn(&str) -> f32) -> String {
    if measure(name) <= max_width {
        return name.to_string();
    }
    let mut kept: Vec<char> = name.chars().collect();
    while !kept.is_empty() {
        kept.pop();
        let candidate: String = kept.iter().collect::<String>() + ELLIPSIS;
        if measure(&candidate) <= max_width {
            return candidate;
        }
    }
    ELLIPSIS.to_string()
}

fn text_rows(name: &str, class: &str, measure: impl Fn(&str) -> f32) -> Vec<TextRow> {
    let name = if name.is_empty() { "Unknown" } else { name };
    let class_width = measure(class);
    let class_fits = class_width <= (COLUMN_RIGHT - COLUMN_X) / 2.0;
    let class_x = COLUMN_RIGHT - class_width;
    let name_max_width = if class_fits {
        class_x - NAME_CLASS_GAP - COLUMN_X
    } else {
        COLUMN_RIGHT - COLUMN_X
    };
    let mut rows = vec![TextRow {
        text: elide(name, name_max_width, &measure),
        x: COLUMN_X,
        color: TEXT_GOLD,
    }];
    if class_fits {
        rows.push(TextRow {
            text: class.to_string(),
            x: class_x,
            color: TEXT_DIM,
        });
    }
    rows
}

fn mode_labels(character: &Character) -> impl Iterator<Item = (&'static str, [f32; 4])> {
    [
        (character.pk_mode, "Đồ sát", PK_LABEL),
        (character.walking, "Đi bộ", TEXT),
        (character.meditating, "Ngồi thiền", TEXT),
        (character.transferring, "Truyền công", TEXT),
    ]
    .into_iter()
    .filter_map(|(shown, label, color)| shown.then_some((label, color)))
}

/// A zero `next_base_exp` means there is no further level.
fn exp_label(base_exp: u32, next_base_exp: u32) -> (f32, String) {
    if next_base_exp == 0 {
        return (1.0, "MAX".to_string());
    }
    let fraction = bar_fraction(base_exp.into(), next_base_exp.into());
    (fraction, format!("{:.2}%", fraction * 100.0))
}

fn exp_tooltip(base_exp: u32, next_base_exp: u32) -> String {
    if next_base_exp == 0 {
        return "Kinh nghiệm: MAX".to_string();
    }
    format!(
        "Kinh nghiệm: {}/{}",
        format_thousands(base_exp.into()),
        format_thousands(next_base_exp.into())
    )
}

/// The player frame anchored to the top-left corner, base EXP bar included.
pub struct BasicInfoWindow {
    pub has_grf_textures: bool,
    hidden: bool,
    hp_shadow: f32,
    sp_shadow: f32,
    stamina_shadow: f32,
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
            stamina_shadow: 1.0,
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
        name: Option<&str>,
    ) {
        let fraction = bar_fraction(current, max);
        Self::update_shadow(shadow, fraction, ui.elapsed_secs);

        let r = Rect::new(COLUMN_X, top, COLUMN_RIGHT - COLUMN_X, BAR_H);
        let shadow_color = [fill[0], fill[1], fill[2], SHADOW_ALPHA];
        hud::draw_bar(ui, r, *shadow, shadow_color, bg, None);
        let label = match name {
            Some(name) => format!("{name} {current}/{max}"),
            None => format!("{current}/{max}"),
        };
        hud::draw_bar(ui, r, fraction, fill, NO_BG, Some(&label));
    }

    fn draw_exp_bar(ui: &mut UiFrame, base_exp: u32, next_base_exp: u32) {
        let rect = Rect::new(EXP_LEFT, EXP_TOP, EXP_RIGHT - EXP_LEFT, EXP_H);
        let hovered = ui.interact(EXP_BAR_ID, rect).hovered();
        let (fraction, label) = exp_label(base_exp, next_base_exp);
        hud::draw_bar(ui, rect, fraction, EXP_FILL, EXP_BG, Some(&label));
        if hovered {
            let text = exp_tooltip(base_exp, next_base_exp);
            ui.tooltip(ui.ctx.mouse_x, ui.ctx.mouse_y, &text);
        }
    }

    fn draw_text_rows(ui: &mut UiFrame, character: &Character, job_class: u16) {
        let baseline = NAME_TOP + ui.atlas.ascent;
        let rows = text_rows(&character.name, job_class_name(job_class), |text| {
            ui.atlas.measure_text(text)
        });
        for row in rows {
            ui.text(row.x, baseline, &row.text, row.color);
        }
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

        hud::draw_panel(ui, FRAME);
        hud::draw_portrait(ui, PORTRAIT, &character.name);
        let base_level = character.base_level.to_string();
        hud::draw_badge(ui, BADGE_CX, BADGE_CY, BADGE_RADIUS, &base_level);

        Self::draw_text_rows(ui, character, ctx.job_class);
        Self::draw_gauge(
            ui,
            HP_TOP,
            (character.hp.into(), character.max_hp.into()),
            &mut self.hp_shadow,
            HP_FILL,
            HP_BG,
            None,
        );
        Self::draw_gauge(
            ui,
            SP_TOP,
            (character.sp.into(), character.max_sp.into()),
            &mut self.sp_shadow,
            SP_FILL,
            SP_BG,
            None,
        );
        // A server without stamina never reports a maximum.
        if character.max_stamina > 0 {
            Self::draw_gauge(
                ui,
                STAMINA_TOP,
                (character.stamina.into(), character.max_stamina.into()),
                &mut self.stamina_shadow,
                STAMINA_FILL,
                STAMINA_BG,
                Some("Thể lực"),
            );
        }
        Self::draw_exp_bar(ui, character.base_exp, character.next_base_exp);
        for (row, (label, color)) in mode_labels(character).enumerate() {
            let y = NAME_TOP + ui.atlas.ascent + row as f32 * MODE_LABEL_LINE_H;
            ui.text(MODE_LABEL_X, y, label, color);
        }

        if portrait.clicked() {
            vec![GameEvent::ToggleCharacterInfo]
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ragnarok_game::data_table::DataTable;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::draw::{DrawCall, TextureRef};
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::{TestFrame, test_frame};

    const IN_PORTRAIT: (f32, f32) = (44.0, 44.0);
    const IN_FRAME_ONLY: (f32, f32) = (200.0, 60.0);
    const OUTSIDE: (f32, f32) = (400.0, 300.0);

    struct Built {
        events: Vec<GameEvent>,
        pointer_taken: bool,
        interactive: bool,
        draws: Vec<DrawCall>,
        tooltip: Vec<DrawCall>,
    }

    fn build_on(
        win: &mut BasicInfoWindow,
        character: &mut Character,
        (screen_w, screen_h): (f32, f32),
        (x, y): (f32, f32),
    ) -> Built {
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(screen_w, screen_h);
        ctx.mouse_x = x;
        ctx.mouse_y = y;
        ctx.mouse_clicked = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(character, &data);
        let events = win.build(&mut ui, &mut build_ctx);
        Built {
            events,
            pointer_taken: ui.any_hovered,
            interactive: ui.any_interactive_hovered,
            draws: std::mem::take(&mut ui.draw_calls),
            tooltip: std::mem::take(&mut ui.tooltip_draw_calls),
        }
    }

    fn click(win: &mut BasicInfoWindow, at: (f32, f32)) -> Built {
        let mut character = leveling_character();
        build_on(win, &mut character, (800.0, 600.0), at)
    }

    fn leveling_character() -> Character {
        let mut character = Character::new();
        character.name = "demo_v1".into();
        character.base_exp = 185_000;
        character.next_base_exp = 300_000;
        character
    }

    fn on_exp_bar() -> (f32, f32) {
        ((EXP_LEFT + EXP_RIGHT) / 2.0, EXP_TOP + EXP_H / 2.0)
    }

    fn exp_fill_width(draws: &[DrawCall]) -> Option<f32> {
        let xs: Vec<f32> = draws
            .iter()
            .flat_map(|call| &call.vertices)
            .filter(|v| v.color == EXP_FILL)
            .map(|v| v.position[0])
            .collect();
        let left = xs.iter().copied().reduce(f32::min)?;
        let right = xs.iter().copied().reduce(f32::max)?;
        Some(right - left)
    }

    fn glyphs(calls: &[DrawCall]) -> Vec<([f32; 2], [f32; 2])> {
        calls
            .iter()
            .flat_map(|call| &call.vertices)
            .map(|v| (v.position, v.tex_coord))
            .collect()
    }

    fn tooltip_for((x, y): (f32, f32), text: &str) -> Vec<DrawCall> {
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        let mut ui = test_frame(&mut ctx, &mut state);
        ui.tooltip(x, y, text);
        std::mem::take(&mut ui.tooltip_draw_calls)
    }

    #[test]
    fn exp_label_is_the_fraction_and_a_two_decimal_percent() {
        assert_eq!(exp_label(4651, 10000), (0.4651, "46.51%".to_string()));
        assert_eq!(exp_label(0, 100), (0.0, "0.00%".to_string()));
    }

    #[test]
    fn exp_label_without_a_next_level_is_a_full_max_bar() {
        assert_eq!(exp_label(5, 0), (1.0, "MAX".to_string()));
        assert_eq!(exp_label(0, 0), (1.0, "MAX".to_string()));
    }

    #[test]
    fn exp_label_clamps_exp_beyond_the_next_level() {
        assert_eq!(exp_label(150, 100), (1.0, "100.00%".to_string()));
    }

    #[test]
    fn exp_tooltip_shows_grouped_numbers_or_max() {
        assert_eq!(
            exp_tooltip(185_000, 300_000),
            "Kinh nghiệm: 185,000/300,000"
        );
        assert_eq!(exp_tooltip(5, 0), "Kinh nghiệm: MAX");
        assert_eq!(
            exp_tooltip(u32::MAX, u32::MAX),
            "Kinh nghiệm: 4,294,967,295/4,294,967,295"
        );
    }

    #[test]
    #[allow(clippy::assertions_on_constants)]
    fn exp_bar_sits_inside_the_frame_below_every_gauge() {
        assert!(EXP_TOP >= BADGE_CY + BADGE_RADIUS);
        assert!(EXP_TOP >= STAMINA_TOP + BAR_H);
        assert!(EXP_TOP + EXP_H <= BASIC_INFO_FRAME_BOTTOM);
        assert!(EXP_LEFT >= FRAME.x);
        assert!(EXP_RIGHT <= FRAME.x + FRAME.w);
    }

    #[test]
    fn exp_bar_is_drawn_in_the_frame_not_at_the_screen_bottom() {
        for screen in [(1024.0, 768.0), (1920.0, 1080.0)] {
            let built = build_on(
                &mut BasicInfoWindow::new(),
                &mut leveling_character(),
                screen,
                OUTSIDE,
            );
            let lowest = built
                .draws
                .iter()
                .flat_map(|call| &call.vertices)
                .map(|v| v.position[1])
                .fold(0.0f32, f32::max);
            assert!(
                lowest <= BASIC_INFO_FRAME_BOTTOM,
                "{screen:?}: drawn down to {lowest}"
            );
            assert!(exp_fill_width(&built.draws).is_some(), "{screen:?}");
        }
    }

    #[test]
    fn exp_bar_fill_follows_the_character_exp() {
        let mut character = leveling_character();
        character.base_exp = 75_000;
        let built = build_on(
            &mut BasicInfoWindow::new(),
            &mut character,
            (800.0, 600.0),
            OUTSIDE,
        );
        let width = exp_fill_width(&built.draws).expect("an EXP fill quad");
        assert!(
            (width - (EXP_RIGHT - EXP_LEFT) * 0.25).abs() < 0.001,
            "fill width {width}"
        );
    }

    #[test]
    fn hovering_the_exp_bar_shows_the_exp_tooltip_and_click_does_nothing() {
        let built = click(&mut BasicInfoWindow::new(), on_exp_bar());
        assert!(built.events.is_empty());
        assert!(built.pointer_taken);
        assert!(!built.interactive);
        assert!(!built.tooltip.is_empty(), "no tooltip over the EXP bar");
        let expected = tooltip_for(on_exp_bar(), "Kinh nghiệm: 185,000/300,000");
        assert_eq!(glyphs(&built.tooltip), glyphs(&expected));
    }

    #[test]
    fn no_exp_tooltip_away_from_the_bar() {
        let on_bar = click(&mut BasicInfoWindow::new(), on_exp_bar());
        assert!(!on_bar.tooltip.is_empty(), "no tooltip over the EXP bar");
        let beside = click(&mut BasicInfoWindow::new(), IN_FRAME_ONLY);
        assert!(beside.tooltip.is_empty());
    }

    #[test]
    fn exp_bar_shows_without_stamina() {
        let mut character = leveling_character();
        character.max_stamina = 0;
        let built = build_on(
            &mut BasicInfoWindow::new(),
            &mut character,
            (800.0, 600.0),
            OUTSIDE,
        );
        assert!(exp_fill_width(&built.draws).is_some());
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

        let over_exp = click(&mut win, on_exp_bar());
        assert!(over_exp.events.is_empty());
        assert!(!over_exp.pointer_taken);
        assert!(over_exp.draws.is_empty());
        assert!(over_exp.tooltip.is_empty());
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

    struct Hud {
        stamina_shadow: f32,
        text_calls: usize,
        has_pk_color: bool,
    }

    fn hud(setup: impl FnOnce(&mut Character)) -> Hud {
        let mut win = BasicInfoWindow::new();
        let mut character = Character::new();
        character.stamina = 40;
        character.max_stamina = 100;
        setup(&mut character);
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        // A third of a second drains the shadow exactly onto the fill; longer overshoots.
        let mut ui = TestFrame::new()
            .elapsed(1.0 / 3.0)
            .build(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(&mut character, &data);

        win.build(&mut ui, &mut build_ctx);

        Hud {
            stamina_shadow: win.stamina_shadow,
            text_calls: ui
                .draw_calls
                .iter()
                .filter(|call| matches!(call.texture, TextureRef::FontAtlas))
                .count(),
            has_pk_color: ui
                .draw_calls
                .iter()
                .any(|call| call.vertices.iter().any(|v| v.color == PK_LABEL)),
        }
    }

    #[test]
    fn basic_info_shows_stamina_and_mode_labels() {
        let plain = hud(|_| {});
        assert!(
            (plain.stamina_shadow - 0.4).abs() < 0.001,
            "stamina fraction {}",
            plain.stamina_shadow
        );
        assert!(!plain.has_pk_color);

        let pk = hud(|c| c.pk_mode = true);
        assert_eq!(pk.text_calls, plain.text_calls + 1);
        assert!(pk.has_pk_color);

        let walking = hud(|c| c.walking = true);
        assert_eq!(walking.text_calls, plain.text_calls + 1);
        assert!(!walking.has_pk_color);

        let both = hud(|c| {
            c.pk_mode = true;
            c.walking = true;
        });
        assert_eq!(both.text_calls, plain.text_calls + 2);

        let without_stamina = hud(|c| c.max_stamina = 0);
        assert_eq!(without_stamina.text_calls, plain.text_calls - 1);

        let mut character = Character::new();
        character.pk_mode = true;
        character.walking = true;
        let labels: Vec<&str> = mode_labels(&character).map(|label| label.0).collect();
        assert_eq!(labels, ["Đồ sát", "Đi bộ"]);
        assert_eq!(mode_labels(&Character::new()).count(), 0);

        let meditating = hud(|c| c.meditating = true);
        assert_eq!(meditating.text_calls, plain.text_calls + 1);
        assert!(!meditating.has_pk_color);
        character.meditating = true;
        let labels: Vec<&str> = mode_labels(&character).map(|label| label.0).collect();
        assert_eq!(labels, ["Đồ sát", "Đi bộ", "Ngồi thiền"]);
        character.meditating = false;
        character.transferring = true;
        let labels: Vec<&str> = mode_labels(&character).map(|label| label.0).collect();
        assert_eq!(labels, ["Đồ sát", "Đi bộ", "Truyền công"]);
        const {
            assert!(STAMINA_TOP >= SP_TOP + BAR_H);
            assert!(STAMINA_TOP + BAR_H <= BASIC_INFO_FRAME_BOTTOM);
        }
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
}
