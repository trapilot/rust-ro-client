//! Full-width base EXP bar on the bottom edge of the screen. Not interactive.

use ragnarok_ui::frame::UiFrame;

/// Fill fraction and label of the EXP bar. A zero `next_base_exp` means there is
/// no further level.
pub fn exp_label(_base_exp: u32, _next_base_exp: u32) -> (f32, String) {
    todo!()
}

pub fn draw_exp_bar(_ui: &mut UiFrame, _base_exp: u32, _next_base_exp: u32) {
    todo!()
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
