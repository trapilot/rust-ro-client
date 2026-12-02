pub mod char_create_window;
pub mod char_select_window;
pub mod login_server_list_window;
pub mod login_window;
pub mod server_list_window;

use ragnarok_ui::draw::{self, DrawCall, TextureRef};
use ragnarok_ui::frame::UiFrame;

/// Draws a full-screen background behind an account-flow screen, scaled to cover
/// the screen without distortion. When `texture` is `None` nothing is drawn and
/// the renderer's clear color shows.
pub fn draw_background(ui: &mut UiFrame, texture: Option<&str>, texture_size: Option<(u32, u32)>) {
    let Some(name) = texture else {
        return;
    };
    let (uv_min, uv_max) = match texture_size {
        Some(size) => cover_uv((ui.ctx.screen_width, ui.ctx.screen_height), size),
        None => ([0.0, 0.0], [1.0, 1.0]),
    };
    let (verts, indices) = draw::quad_vertices_uv(
        0.0,
        0.0,
        ui.ctx.screen_width,
        ui.ctx.screen_height,
        uv_min,
        uv_max,
        [1.0, 1.0, 1.0, 1.0],
    );
    ui.draw_calls.push(DrawCall {
        vertices: verts.to_vec(),
        indices: indices.to_vec(),
        texture: TextureRef::Named(name.to_string()),
    });
}

pub fn cover_uv(screen: (f32, f32), texture: (u32, u32)) -> ([f32; 2], [f32; 2]) {
    const FULL: ([f32; 2], [f32; 2]) = ([0.0, 0.0], [1.0, 1.0]);
    let (screen_w, screen_h) = screen;
    let valid = screen_w.is_finite() && screen_h.is_finite() && screen_w > 0.0 && screen_h > 0.0;
    if !valid || texture.0 == 0 || texture.1 == 0 {
        return FULL;
    }
    let screen_aspect = screen_w / screen_h;
    let texture_aspect = texture.0 as f32 / texture.1 as f32;
    if texture_aspect > screen_aspect {
        let visible = screen_aspect / texture_aspect;
        let margin = (1.0 - visible) / 2.0;
        ([margin, 0.0], [1.0 - margin, 1.0])
    } else {
        let visible = texture_aspect / screen_aspect;
        let margin = (1.0 - visible) / 2.0;
        ([0.0, margin], [1.0, 1.0 - margin])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    #[test]
    fn draw_background_pushes_fullscreen_quad_or_nothing() {
        let mut ctx = UiContext::new(1024.0, 768.0);
        let mut state = StateCache::new();

        let mut ui = test_frame(&mut ctx, &mut state);
        draw_background(&mut ui, None, None);
        assert!(ui.draw_calls.is_empty());

        let mut ui = test_frame(&mut ctx, &mut state);
        draw_background(&mut ui, Some("bg.bmp"), None);
        assert_eq!(ui.draw_calls.len(), 1);
        match &ui.draw_calls[0].texture {
            TextureRef::Named(n) => assert_eq!(n, "bg.bmp"),
            _ => panic!("expected named texture"),
        }
        let xs: Vec<f32> = ui.draw_calls[0]
            .vertices
            .iter()
            .map(|v| v.position[0])
            .collect();
        assert!(xs.iter().cloned().fold(f32::MIN, f32::max) >= 1024.0);
    }

    const UV_EPS: f32 = 1e-4;

    fn assert_uv(actual: ([f32; 2], [f32; 2]), min: [f32; 2], max: [f32; 2]) {
        for (a, e) in actual
            .0
            .iter()
            .chain(actual.1.iter())
            .zip(min.iter().chain(max.iter()))
        {
            assert!((a - e).abs() < UV_EPS, "uv {actual:?} != {min:?}..{max:?}");
        }
    }

    #[test]
    fn cover_uv_crops_4_3_on_16_9_vertically() {
        assert_uv(
            cover_uv((1920.0, 1080.0), (1024, 768)),
            [0.0, 0.125],
            [1.0, 0.875],
        );
    }

    #[test]
    fn cover_uv_crops_wide_texture_horizontally() {
        assert_uv(
            cover_uv((1024.0, 768.0), (1920, 1080)),
            [0.125, 0.0],
            [0.875, 1.0],
        );
    }

    #[test]
    fn cover_uv_same_aspect_is_full() {
        assert_uv(
            cover_uv((1920.0, 1080.0), (1280, 720)),
            [0.0, 0.0],
            [1.0, 1.0],
        );
    }

    #[test]
    fn cover_uv_invalid_sizes_fall_back_to_full() {
        assert_uv(cover_uv((1920.0, 1080.0), (0, 0)), [0.0, 0.0], [1.0, 1.0]);
        assert_uv(cover_uv((0.0, 1080.0), (1024, 768)), [0.0, 0.0], [1.0, 1.0]);
        assert_uv(cover_uv((1920.0, 0.0), (1024, 768)), [0.0, 0.0], [1.0, 1.0]);
        assert_uv(
            cover_uv((f32::NAN, 1080.0), (1024, 768)),
            [0.0, 0.0],
            [1.0, 1.0],
        );
    }

    fn background_vertices(
        size: Option<(u32, u32)>,
    ) -> Vec<ragnarok_renderer::ui_renderer::UiVertex> {
        let mut ctx = UiContext::new(1920.0, 1080.0);
        let mut state = StateCache::new();
        let mut ui = test_frame(&mut ctx, &mut state);
        draw_background(&mut ui, Some("bg.bmp"), size);
        assert_eq!(ui.draw_calls.len(), 1);
        ui.draw_calls[0].vertices.clone()
    }

    fn range(values: impl Iterator<Item = f32>) -> (f32, f32) {
        values.fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
    }

    #[test]
    fn draw_background_uses_cover_uv() {
        let verts = background_vertices(Some((1024, 768)));
        let (x_lo, x_hi) = range(verts.iter().map(|v| v.position[0]));
        let (y_lo, y_hi) = range(verts.iter().map(|v| v.position[1]));
        let (v_lo, v_hi) = range(verts.iter().map(|v| v.tex_coord[1]));
        assert_eq!((x_lo, x_hi, y_lo, y_hi), (0.0, 1920.0, 0.0, 1080.0));
        assert!((v_lo - 0.125).abs() < UV_EPS && (v_hi - 0.875).abs() < UV_EPS);
    }

    #[test]
    fn draw_background_without_size_stretches() {
        let verts = background_vertices(None);
        let (x_lo, x_hi) = range(verts.iter().map(|v| v.position[0]));
        let (y_lo, y_hi) = range(verts.iter().map(|v| v.position[1]));
        let (u_lo, u_hi) = range(verts.iter().map(|v| v.tex_coord[0]));
        let (v_lo, v_hi) = range(verts.iter().map(|v| v.tex_coord[1]));
        assert_eq!((x_lo, x_hi, y_lo, y_hi), (0.0, 1920.0, 0.0, 1080.0));
        assert_eq!((u_lo, u_hi, v_lo, v_hi), (0.0, 1.0, 0.0, 1.0));
    }
}
