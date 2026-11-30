//! Procedural drawing for the JX1-style HUD. There is no art for it, so every
//! piece is built from `TextureRef::White` quads and text.

use ragnarok_renderer::ui_renderer::UiVertex;
use ragnarok_ui::draw::{self, DrawCall, TextureRef};
use ragnarok_ui::frame::{Response, UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub const PANEL_BG: [f32; 4] = [0.06, 0.05, 0.04, 0.82];
pub const PANEL_BORDER: [f32; 4] = [0.78, 0.62, 0.30, 1.0];
pub const PANEL_BORDER_DARK: [f32; 4] = [0.35, 0.26, 0.12, 1.0];
pub const TEXT: [f32; 4] = [0.96, 0.93, 0.85, 1.0];
pub const TEXT_GOLD: [f32; 4] = [1.0, 0.84, 0.40, 1.0];
pub const TEXT_DIM: [f32; 4] = [0.60, 0.57, 0.50, 1.0];
pub const TEXT_WARN: [f32; 4] = [1.0, 0.32, 0.25, 1.0];
pub const HP_FILL: [f32; 4] = [0.78, 0.10, 0.08, 1.0];
pub const HP_BG: [f32; 4] = [0.25, 0.04, 0.03, 0.90];
pub const SP_FILL: [f32; 4] = [0.16, 0.42, 0.86, 1.0];
pub const SP_BG: [f32; 4] = [0.04, 0.10, 0.25, 0.90];
pub const EXP_FILL: [f32; 4] = [0.36, 0.78, 0.22, 1.0];
pub const EXP_BG: [f32; 4] = [0.06, 0.15, 0.04, 0.90];
pub const BUTTON_HOVER: [f32; 4] = [0.30, 0.22, 0.10, 0.95];

const PANEL_RADIUS: f32 = 4.0;

// EXP bar strip 14 + one skill-bar row 34 + gap 4
pub const HUD_BOTTOM_RESERVED: f32 = 52.0;

/// Offset of the HUD clock from UTC (Vietnam time).
pub const HUD_CLOCK_UTC_OFFSET_HOURS: i32 = 7;

/// `HH:MM`, 24 h, of `unix_secs` shifted by `utc_offset_hours`.
pub fn format_clock(unix_secs: u64, utc_offset_hours: i32) -> String {
    const DAY: i64 = 86_400;
    let local = (unix_secs % DAY as u64) as i64 + i64::from(utc_offset_hours) * 3600;
    let secs = local.rem_euclid(DAY);
    format!("{:02}:{:02}", secs / 3600, secs % 3600 / 60)
}

pub fn bar_fraction(current: u64, max: u64) -> f32 {
    if max == 0 {
        return 0.0;
    }
    (current as f64 / max as f64).min(1.0) as f32
}

/// Natural HP/SP regeneration stops from half of max weight.
pub fn is_overweight(weight: i32, max_weight: i32) -> bool {
    max_weight > 0 && i64::from(weight) * 2 >= i64::from(max_weight)
}

pub fn portrait_initial(name: &str) -> char {
    name.chars()
        .next()
        .filter(char::is_ascii_alphanumeric)
        .map_or('?', |c| c.to_ascii_uppercase())
}

fn push_white(ui: &mut UiFrame, vertices: Vec<UiVertex>, indices: Vec<u32>) {
    ui.draw_calls.push(DrawCall {
        vertices,
        indices,
        texture: TextureRef::White,
    });
}

fn fill_rect(ui: &mut UiFrame, r: Rect, color: [f32; 4]) {
    let (v, i) = draw::quad_vertices(r.x, r.y, r.w, r.h, color);
    push_white(ui, v.to_vec(), i.to_vec());
}

fn fill_rounded(ui: &mut UiFrame, r: Rect, radius: f32, color: [f32; 4]) {
    let (v, i) = draw::rounded_rect(r.x, r.y, r.w, r.h, radius, color);
    push_white(ui, v, i);
}

/// 1px ring along the inside of a rounded rect. Drawn as its own mesh because
/// the panel fill is translucent, so a larger border-colored rect underneath
/// would show through.
fn outline(ui: &mut UiFrame, r: Rect, radius: f32, color: [f32; 4]) {
    use std::f32::consts::{FRAC_PI_2, PI};
    const SEG: u32 = 6;
    let radius = radius.min(r.w.min(r.h) * 0.5).max(1.0);
    let corners = [
        (r.x + radius, r.y + radius, PI),
        (r.x + r.w - radius, r.y + radius, PI + FRAC_PI_2),
        (r.x + r.w - radius, r.y + r.h - radius, 0.0),
        (r.x + radius, r.y + r.h - radius, FRAC_PI_2),
    ];
    let mut vertices = Vec::new();
    for (cx, cy, start) in corners {
        for step in 0..=SEG {
            let angle = start + FRAC_PI_2 * step as f32 / SEG as f32;
            let (sin, cos) = angle.sin_cos();
            for dist in [radius, radius - 1.0] {
                vertices.push(UiVertex {
                    position: [cx + dist * cos, cy + dist * sin],
                    tex_coord: [0.0, 0.0],
                    color,
                });
            }
        }
    }
    let count = vertices.len() as u32;
    let indices = (0..count)
        .step_by(2)
        .flat_map(|outer| {
            let inner = outer + 1;
            let next_outer = (outer + 2) % count;
            let next_inner = next_outer + 1;
            [outer, next_outer, inner, inner, next_outer, next_inner]
        })
        .collect();
    push_white(ui, vertices, indices);
}

/// Text centered on both axes inside `r`.
fn label_centered(ui: &mut UiFrame, r: Rect, text: &str, color: [f32; 4]) {
    let baseline = r.y + (r.h - ui.atlas.line_height) * 0.5 + ui.atlas.ascent;
    ui.text_centered(r.x, baseline.round(), r.w, text, color);
}

pub fn draw_panel(ui: &mut UiFrame, r: Rect) {
    fill_rounded(ui, r, PANEL_RADIUS, PANEL_BG);
    outline(ui, r, PANEL_RADIUS, PANEL_BORDER);
}

pub fn draw_bar(
    ui: &mut UiFrame,
    r: Rect,
    fraction: f32,
    fill: [f32; 4],
    bg: [f32; 4],
    label: Option<&str>,
) {
    fill_rect(ui, r, bg);
    let fill_w = r.w * fraction.clamp(0.0, 1.0);
    if fill_w > 0.0 {
        fill_rect(ui, Rect::new(r.x, r.y, fill_w, r.h), fill);
    }
    outline(ui, r, 0.0, PANEL_BORDER_DARK);
    if let Some(label) = label {
        label_centered(ui, r, label, TEXT);
    }
}

pub fn draw_badge(ui: &mut UiFrame, cx: f32, cy: f32, radius: f32, text: &str) {
    let r = Rect::new(cx - radius, cy - radius, radius * 2.0, radius * 2.0);
    fill_rounded(ui, r, radius, PANEL_BG);
    outline(ui, r, radius, PANEL_BORDER);
    label_centered(ui, r, text, TEXT_GOLD);
}

pub fn draw_portrait(ui: &mut UiFrame, r: Rect, name: &str) {
    draw_panel(ui, r);
    label_centered(ui, r, &portrait_initial(name).to_string(), TEXT_GOLD);
}

pub fn hud_button(ui: &mut UiFrame, id: WidgetId, r: Rect, label: &str) -> Response {
    let response = ui.interact(id, r);
    if response.hovered() {
        ui.any_interactive_hovered = true;
    }
    let bg = if response.hovered() {
        BUTTON_HOVER
    } else {
        PANEL_BG
    };
    fill_rounded(ui, r, PANEL_RADIUS, bg);
    outline(ui, r, PANEL_RADIUS, PANEL_BORDER);
    label_centered(ui, r, label, TEXT_GOLD);
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    #[test]
    fn bar_fraction_is_current_over_max_clamped() {
        assert_eq!(bar_fraction(50, 100), 0.5);
        assert_eq!(bar_fraction(150, 100), 1.0);
        assert_eq!(bar_fraction(0, 100), 0.0);
    }

    #[test]
    fn bar_fraction_of_an_empty_max_is_zero() {
        assert_eq!(bar_fraction(0, 0), 0.0);
        assert_eq!(bar_fraction(10, 0), 0.0);
    }

    #[test]
    fn nothing_is_overweight_without_a_max_weight() {
        assert!(!is_overweight(0, 0));
        assert!(!is_overweight(10, 0));
    }

    #[test]
    fn overweight_starts_at_exactly_half_of_max_weight() {
        assert!(!is_overweight(499, 1000));
        assert!(is_overweight(500, 1000));
        assert!(is_overweight(1000, 1000));
        assert!(is_overweight(1500, 1000));
    }

    #[test]
    fn overweight_does_not_round_half_of_an_odd_max_weight() {
        assert!(!is_overweight(500, 1001));
        assert!(is_overweight(501, 1001));
    }

    #[test]
    fn overweight_handles_extreme_and_negative_weights() {
        assert!(is_overweight(i32::MAX, i32::MAX));
        assert!(!is_overweight(0, -10));
        assert!(!is_overweight(10, -10));
        assert!(!is_overweight(-1, 1000));
    }

    #[test]
    fn portrait_initial_is_the_uppercased_first_ascii_alphanumeric() {
        assert_eq!(portrait_initial("demo_v1"), 'D');
        assert_eq!(portrait_initial("7th"), '7');
    }

    #[test]
    fn portrait_initial_falls_back_to_a_question_mark() {
        assert_eq!(portrait_initial(""), '?');
        assert_eq!(portrait_initial("\u{110}ao"), '?');
        assert_eq!(portrait_initial("_gm"), '?');
    }

    #[test]
    fn format_clock_shows_the_offset_time_of_day() {
        assert_eq!(format_clock(0, 7), "07:00");
        assert_eq!(format_clock(3600 * 17 + 60 * 5, 7), "00:05");
        assert_eq!(format_clock(86399, 0), "23:59");
        assert_eq!(
            format_clock(86400 * 20_000 + 3600 * 9 + 60 * 8 + 59, 0),
            "09:08"
        );
        assert_eq!(format_clock(0, -1), "23:00");
    }

    fn click_button_at(x: f32, y: f32) -> bool {
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = x;
        ctx.mouse_y = y;
        ctx.mouse_clicked = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        hud_button(
            &mut ui,
            WidgetId(1),
            Rect::new(10.0, 10.0, 40.0, 20.0),
            "Bag",
        )
        .clicked()
    }

    #[test]
    fn hud_button_is_clicked_only_inside_its_rect() {
        assert!(click_button_at(30.0, 20.0));
        assert!(!click_button_at(60.0, 20.0));
        assert!(!click_button_at(30.0, 40.0));
    }
}
