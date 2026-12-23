use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::event::GameEvent;
use ragnarok_ui::frame::UiFrame;

const FRAME_WIDTH: f32 = 240.0;
const FRAME_HEIGHT: f32 = 38.0;
const TOP_Y: f32 = 8.0;
const BAR_WIDTH: f32 = 220.0;
const BAR_HEIGHT: f32 = 14.0;
const LOW_PERCENT: u8 = 25;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetFrameView {
    pub name: Option<String>,
    pub level: u16,
    pub hp: u32,
    pub max_hp: u32,
    pub percent: u8,
}

impl TargetFrameView {
    pub fn title(&self) -> String {
        todo!()
    }

    pub fn hp_label(&self) -> String {
        todo!()
    }

    pub fn fill_ratio(&self) -> f32 {
        todo!()
    }

    pub fn is_low(&self) -> bool {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetFrameColors {
    pub background: [f32; 4],
    pub border: [f32; 4],
    pub fill: [f32; 4],
    pub fill_low: [f32; 4],
}

impl Default for TargetFrameColors {
    fn default() -> Self {
        Self {
            background: [0.0, 0.0, 0.0, 0.6],
            border: [0.0, 0.0, 0.0, 1.0],
            fill: [1.0, 0.0, 0.9, 1.0],
            fill_low: [1.0, 1.0, 0.0, 1.0],
        }
    }
}

pub struct TargetFrame {
    pub has_grf_textures: bool,
    view: Option<TargetFrameView>,
    colors: TargetFrameColors,
}

impl Default for TargetFrame {
    fn default() -> Self {
        Self::new()
    }
}

impl TargetFrame {
    pub fn new() -> Self {
        Self {
            has_grf_textures: false,
            view: None,
            colors: TargetFrameColors::default(),
        }
    }

    pub fn set_view(&mut self, view: Option<TargetFrameView>) {
        self.view = view;
    }

    pub fn set_colors(&mut self, colors: TargetFrameColors) {
        self.colors = colors;
    }
}

impl InGameWindow for TargetFrame {
    fn build(&mut self, _ui: &mut UiFrame, _ctx: &mut BuildCtx) -> Vec<GameEvent> {
        vec![]
    }
}

impl Window for TargetFrame {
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

#[cfg(test)]
mod tests {
    use super::*;
    use ragnarok_game::character::Character;
    use ragnarok_game::data_table::DataTable;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::TestFrame;

    const NORMAL: [f32; 4] = [0.1, 0.8, 0.2, 1.0];
    const LOW: [f32; 4] = [0.9, 0.7, 0.1, 1.0];

    fn view(name: Option<&str>, hp: u32, percent: u8) -> TargetFrameView {
        TargetFrameView {
            name: name.map(str::to_string),
            level: 12,
            hp,
            max_hp: 5000,
            percent,
        }
    }

    fn colors() -> TargetFrameColors {
        TargetFrameColors {
            fill: NORMAL,
            fill_low: LOW,
            ..TargetFrameColors::default()
        }
    }

    fn draw(frame: &mut TargetFrame) -> Vec<ragnarok_ui::draw::DrawCall> {
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        let mut ui = TestFrame::new().elapsed(0.0).build(&mut ctx, &mut state);
        let mut character = Character::new();
        frame.build(
            &mut ui,
            &mut BuildCtx::test(&mut character, &DataTable::default()),
        );
        ui.draw_calls
    }

    fn fill_quad_width(calls: &[ragnarok_ui::draw::DrawCall], color: [f32; 4]) -> Option<f32> {
        calls
            .iter()
            .filter(|call| call.vertices.iter().all(|v| v.color == color))
            .map(|call| {
                let xs = call.vertices.iter().map(|v| v.position[0]);
                xs.clone().fold(f32::MIN, f32::max) - xs.fold(f32::MAX, f32::min)
            })
            .next()
    }

    #[test]
    fn target_frame_hidden_without_view() {
        let mut frame = TargetFrame::new();
        assert!(draw(&mut frame).is_empty());
    }

    #[test]
    fn target_frame_labels_and_low_color() {
        let low = view(Some("Poring"), 1234, 24);
        assert_eq!(low.title(), "Poring  Lv. 12");
        assert_eq!(low.hp_label(), "1234 / 5000 (24%)");
        assert!((low.fill_ratio() - 0.24).abs() < 1e-6);
        assert!(low.is_low());

        let mut frame = TargetFrame::new();
        frame.set_colors(colors());
        frame.set_view(Some(low));
        let calls = draw(&mut frame);
        let width = fill_quad_width(&calls, LOW).expect("fill drawn in the low color");
        assert!((width - (BAR_WIDTH - 2.0) * 0.24).abs() < 0.01);
        assert!(fill_quad_width(&calls, NORMAL).is_none());
    }

    #[test]
    fn target_frame_without_name_normal_color() {
        let half = view(None, 2500, 50);
        assert_eq!(half.title(), "Lv. 12");
        assert!(!half.is_low());

        let mut frame = TargetFrame::new();
        frame.set_colors(colors());
        frame.set_view(Some(half));
        let calls = draw(&mut frame);
        assert!(fill_quad_width(&calls, NORMAL).is_some());
        assert!(fill_quad_width(&calls, LOW).is_none());
    }

    #[test]
    fn target_frame_builds_headless() {
        let mut frame = TargetFrame::new();
        frame.set_view(Some(view(Some("Poring"), 1234, 24)));
        let calls = draw(&mut frame);
        assert!(!calls.is_empty());
        for position in calls.iter().flat_map(|c| c.vertices.iter().map(|v| v.position)) {
            assert!(
                (280.0..=520.0).contains(&position[0]),
                "x {} outside the centered frame",
                position[0]
            );
            assert!(
                (TOP_Y..=TOP_Y + FRAME_HEIGHT).contains(&position[1]),
                "y {} outside the frame",
                position[1]
            );
        }
        assert_eq!(FRAME_WIDTH, 240.0);
    }
}
