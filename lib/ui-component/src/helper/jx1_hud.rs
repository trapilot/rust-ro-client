//! Procedural drawing for the JX1-style HUD. There is no art for it, so every
//! piece is built from `TextureRef::White` quads and text.

use ragnarok_ui::frame::{Response, UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub fn bar_fraction(_current: u64, _max: u64) -> f32 {
    todo!()
}

pub fn portrait_initial(_name: &str) -> char {
    todo!()
}

pub fn hud_button(_ui: &mut UiFrame, _id: WidgetId, _r: Rect, _label: &str) -> Response {
    todo!()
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
