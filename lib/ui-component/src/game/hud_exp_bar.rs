//! Full-width base EXP bar on the bottom edge of the screen. Not interactive.

use crate::helper::jx1_hud::{EXP_BG, EXP_FILL, bar_fraction, draw_bar};
use ragnarok_ui::frame::UiFrame;
use ragnarok_ui::rect::Rect;

const HEIGHT: f32 = 10.0;

/// Fill fraction and label of the EXP bar. A zero `next_base_exp` means there is
/// no further level.
pub fn exp_label(base_exp: u32, next_base_exp: u32) -> (f32, String) {
    if next_base_exp == 0 {
        return (1.0, "MAX".to_string());
    }
    let fraction = bar_fraction(base_exp.into(), next_base_exp.into());
    (fraction, format!("{:.2}%", fraction * 100.0))
}

pub fn draw_exp_bar(ui: &mut UiFrame, base_exp: u32, next_base_exp: u32) {
    let (fraction, label) = exp_label(base_exp, next_base_exp);
    let rect = Rect::new(
        0.0,
        ui.ctx.screen_height - HEIGHT,
        ui.ctx.screen_width,
        HEIGHT,
    );
    draw_bar(ui, rect, fraction, EXP_FILL, EXP_BG, Some(&label));
}

#[cfg(test)]
mod tests {
    use super::*;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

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
    fn the_exp_bar_does_not_take_the_pointer() {
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = 400.0;
        ctx.mouse_y = 595.0;
        ctx.mouse_clicked = true;
        let mut ui = test_frame(&mut ctx, &mut state);

        draw_exp_bar(&mut ui, 1, 2);

        assert!(!ui.any_hovered);
    }
}
