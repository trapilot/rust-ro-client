use super::basic_info_window::BASIC_INFO_FRAME_BOTTOM;
use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::event::GameEvent;
use ragnarok_game::status_icon::{StatusCategory, status_icon_info};
use ragnarok_ui::draw::{self, DrawCall, TextureRef};
use ragnarok_ui::frame::{UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub const STATUS_ICON_BAR_WINDOW_ID: WidgetId = WidgetId(1900);

const ICON: f32 = 24.0;
const GAP: f32 = 4.0;
const ORIGIN_X: f32 = 8.0;
const ORIGIN_Y: f32 = BASIC_INFO_FRAME_BOTTOM + 4.0;
const ICONS_PER_ROW: usize = 10;
const FINAL_WINDOW_MS: u64 = 60_000;

const WEDGE_NORMAL: [f32; 4] = [1.0, 1.0, 1.0, 0.65];
const WEDGE_FINAL: [f32; 4] = [1.0, 0.59, 0.20, 0.65];

#[derive(Default)]
pub struct StatusIconBarWindow {
    pub has_grf_textures: bool,
}

impl StatusIconBarWindow {
    pub fn new() -> Self {
        Self {
            has_grf_textures: true,
        }
    }
}

/// Top-left corner of the `index`-th visible icon.
fn icon_pos(index: usize) -> (f32, f32) {
    let pitch = ICON + GAP;
    let column = (index % ICONS_PER_ROW) as f32;
    let row = (index / ICONS_PER_ROW) as f32;
    (ORIGIN_X + column * pitch, ORIGIN_Y + row * pitch)
}

fn tooltip_origin(icon: Rect) -> (f32, f32) {
    (icon.x, icon.y + icon.h + GAP)
}

fn category_color(cat: StatusCategory) -> [f32; 4] {
    match cat {
        StatusCategory::Buff => [0.61, 0.79, 0.61, 1.0],
        StatusCategory::Debuff => [0.98, 0.39, 0.39, 1.0],
        StatusCategory::Toggle => [0.75, 0.75, 0.98, 1.0],
    }
}

impl Window for StatusIconBarWindow {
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

impl InGameWindow for StatusIconBarWindow {
    fn build(&mut self, ui: &mut UiFrame, ctx: &mut BuildCtx) -> Vec<GameEvent> {
        let character = &mut *ctx.character;
        let _data = ctx.data;
        let now = ui.ctx.now_ms;
        let mut shown = 0;

        for (i, status) in character.active_statuses.iter().enumerate() {
            let Some(info) = status_icon_info(status.efst) else {
                continue;
            };

            let (x, y) = icon_pos(shown);
            shown += 1;
            let rect = Rect::new(x, y, ICON, ICON);

            if status.icon_loaded {
                let path = ragnarok_resources::texture::effect::named(info.icon);
                let (v, idx) = draw::quad_vertices(x, y, ICON, ICON, [1.0, 1.0, 1.0, 1.0]);
                ui.draw_calls.push(DrawCall {
                    vertices: v.to_vec(),
                    indices: idx.to_vec(),
                    texture: TextureRef::Named(path),
                });
            } else {
                let mut c = category_color(info.category);
                c[3] = 0.55;
                let (v, idx) = draw::quad_vertices(x, y, ICON, ICON, c);
                ui.draw_calls.push(DrawCall {
                    vertices: v.to_vec(),
                    indices: idx.to_vec(),
                    texture: TextureRef::White,
                });
            }

            if let Some(end) = status.end_ms {
                let remaining = end.saturating_sub(now);
                let (color, perc) = if remaining > FINAL_WINDOW_MS {
                    let span = (end - FINAL_WINDOW_MS)
                        .saturating_sub(status.start_ms)
                        .max(1);
                    (
                        WEDGE_NORMAL,
                        (now.saturating_sub(status.start_ms) as f32 / span as f32).clamp(0.0, 1.0),
                    )
                } else {
                    (
                        WEDGE_FINAL,
                        (1.0 - remaining as f32 / FINAL_WINDOW_MS as f32).clamp(0.0, 1.0),
                    )
                };
                if perc > 0.0 {
                    let (v, idx) = draw::square_wedge_vertices(
                        x + ICON * 0.5,
                        y + ICON * 0.5,
                        ICON * 0.5,
                        -std::f32::consts::FRAC_PI_2,
                        perc * std::f32::consts::TAU,
                        color,
                    );
                    ui.draw_calls.push(DrawCall {
                        vertices: v,
                        indices: idx,
                        texture: TextureRef::White,
                    });
                }
            }

            let resp = ui.interact(WidgetId(STATUS_ICON_BAR_WINDOW_ID.0 + 1 + i as u32), rect);
            if resp.hovered() {
                ui.any_interactive_hovered = true;
                self.draw_tooltip(ui, rect, info);
            }
        }

        Vec::new()
    }
}

impl StatusIconBarWindow {
    fn draw_tooltip(
        &self,
        ui: &mut UiFrame,
        rect: Rect,
        info: &ragnarok_game::status_icon::StatusIconInfo,
    ) {
        let mut lines: Vec<(&str, [f32; 4])> = vec![(info.name, category_color(info.category))];
        if !info.description.is_empty() {
            for line in info.description.split('\n') {
                lines.push((line, [0.85, 0.85, 0.85, 1.0]));
            }
        }

        let line_h = ui.atlas.line_height;
        let pad = 6.0;
        let max_w = lines
            .iter()
            .map(|(t, _)| ui.atlas.measure_text(t))
            .fold(0.0f32, f32::max);
        let box_w = max_w + pad * 2.0;
        let box_h = lines.len() as f32 * line_h + pad * 2.0;

        let (tx, ty) = tooltip_origin(rect);

        let (v, idx) = draw::quad_vertices(tx, ty, box_w, box_h, [0.0, 0.0, 0.0, 0.85]);
        ui.tooltip_draw_calls.push(DrawCall {
            vertices: v.to_vec(),
            indices: idx.to_vec(),
            texture: TextureRef::White,
        });

        let mut text_y = ty + pad + line_h;
        for (text, color) in &lines {
            let (v, i) = draw::text_vertices(text, tx + pad, text_y, *color, ui.atlas);
            if !v.is_empty() {
                ui.tooltip_draw_calls.push(DrawCall {
                    vertices: v,
                    indices: i,
                    texture: TextureRef::FontAtlas,
                });
            }
            text_y += line_h;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ragnarok_game::character::{ActiveStatus, Character};
    use ragnarok_game::data_table::DataTable;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    #[test]
    fn icons_run_left_to_right_under_the_player_frame() {
        assert_eq!(icon_pos(0), (8.0, BASIC_INFO_FRAME_BOTTOM + 4.0));
        assert_eq!(
            icon_pos(9),
            (8.0 + 9.0 * 28.0, BASIC_INFO_FRAME_BOTTOM + 4.0)
        );
    }

    #[test]
    fn status_icons_sit_just_below_the_compact_frame() {
        const {
            assert!(BASIC_INFO_FRAME_BOTTOM <= 84.0);
        }
        assert_eq!(icon_pos(0).1, BASIC_INFO_FRAME_BOTTOM + 4.0);
    }

    #[test]
    fn the_eleventh_icon_starts_a_new_row() {
        assert_eq!(icon_pos(10), (8.0, 116.0));
        assert_eq!(icon_pos(21), (36.0, 144.0));
    }

    #[test]
    fn the_tooltip_opens_below_its_icon() {
        let icon = Rect::new(8.0, 70.0, ICON, ICON);
        let (x, y) = tooltip_origin(icon);
        assert_eq!(x, icon.x);
        assert!(y >= icon.y + icon.h, "tooltip y {y} covers the icon");
    }

    fn status(efst: i16) -> ActiveStatus {
        ActiveStatus {
            efst,
            val1: 0,
            start_ms: 0,
            end_ms: None,
            icon_loaded: false,
        }
    }

    fn hovers_an_icon(statuses: Vec<ActiveStatus>, (x, y): (f32, f32)) -> bool {
        let mut character = Character::new();
        character.active_statuses = statuses;
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = x;
        ctx.mouse_y = y;
        let mut ui = test_frame(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        StatusIconBarWindow::new().build(&mut ui, &mut build_ctx);
        ui.any_interactive_hovered
    }

    #[test]
    fn a_status_without_an_icon_leaves_no_gap_in_the_row() {
        let unknown = i16::MAX;
        assert!(status_icon_info(unknown).is_none());

        let statuses = vec![status(unknown), status(0)];

        assert!(hovers_an_icon(statuses.clone(), (20.0, 100.0)));
        assert!(!hovers_an_icon(statuses, (48.0, 100.0)));
    }
}
