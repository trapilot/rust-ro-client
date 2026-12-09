use crate::Window;
use ragnarok_game::event::GameEvent;
use ragnarok_ui::draw::{self, DrawCall, TextureRef};
use ragnarok_ui::frame::{ButtonTextures, UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

const FALLBACK_WIN_W: f32 = 280.0;
const FALLBACK_BTN_W: f32 = 42.0;
const FALLBACK_BTN_H: f32 = 20.0;

const LIST_X: f32 = 12.0;
const LIST_LEFT_FRAC: f32 = 0.40;
const LIST_TOP_FRAC: f32 = 0.14;
const LIST_RIGHT_FRAC: f32 = 0.95;
const LIST_BOTTOM_FRAC: f32 = 0.76;
const ROW_H: f32 = 17.0;
const ROW_PAD_LEFT: f32 = 5.0;
const ROW_PAD_TOP: f32 = 2.0;
const WIN_SCREEN_W_FRAC: f32 = 0.32;
const WIN_SCREEN_H_FRAC: f32 = 0.6;
const WIN_MIN_W: f32 = 300.0;
const MIN_MARGIN: f32 = 4.0;
const BTN_GAP: f32 = 4.0;
const LIST_BTN_GAP: f32 = 4.0;
const WIN_ALPHA: f32 = 0.85;

pub const LOGIN_SERVER_LIST_WINDOW_ID: WidgetId = WidgetId(4400);
const FALLBACK_TITLE_BAR_H: f32 = 30.0;

const OK_ID: WidgetId = WidgetId(4401);
const CANCEL_ID: WidgetId = WidgetId(4402);

const WIN_TEXTURE: &str = ragnarok_resources::ui::login::WIN_SERVICE;

const OK_BTN: ButtonTextures = ButtonTextures {
    normal: ragnarok_resources::ui::BTN_OK,
    hover: ragnarok_resources::ui::BTN_OK_A,
    pressed: ragnarok_resources::ui::BTN_OK_B,
};

const CANCEL_BTN: ButtonTextures = ButtonTextures {
    normal: ragnarok_resources::ui::BTN_CANCEL,
    hover: ragnarok_resources::ui::BTN_CANCEL_A,
    pressed: ragnarok_resources::ui::BTN_CANCEL_B,
};

const SELECTED_COLOR: [f32; 4] = [0.804, 0.878, 1.0, 0.7];
const LIST_BG_COLOR: [f32; 4] = [0.969, 0.969, 0.969, 0.55];
const LIST_BORDER_COLOR: [f32; 4] = [0.78, 0.78, 0.78, 0.6];

pub(crate) struct ServerListLayout {
    pub w: f32,
    pub h: f32,
    #[cfg_attr(not(test), allow(dead_code))]
    pub scale: f32,
    pub list: Rect,
    pub ok: Rect,
    pub cancel: Rect,
}

pub(crate) fn fit_layout(
    tex: (f32, f32),
    ok_btn: (f32, f32),
    cancel_btn: (f32, f32),
    screen: (f32, f32),
) -> ServerListLayout {
    let max_w = (screen.0 * WIN_SCREEN_W_FRAC).max(WIN_MIN_W);
    let max_h = screen.1 * WIN_SCREEN_H_FRAC;
    let scale = (max_w / tex.0).min(max_h / tex.1).min(1.0);
    let w = (tex.0 * scale).floor();
    let h = (tex.1 * scale).floor();

    let margin = (LIST_X * scale).max(MIN_MARGIN);

    let row_h = ok_btn.1.max(cancel_btn.1);
    let row_y = h - margin - row_h;
    let cancel = Rect::new(
        w - margin - cancel_btn.0,
        row_y + row_h - cancel_btn.1,
        cancel_btn.0,
        cancel_btn.1,
    );
    let ok = Rect::new(
        cancel.x - BTN_GAP - ok_btn.0,
        row_y + row_h - ok_btn.1,
        ok_btn.0,
        ok_btn.1,
    );
    let left = (w * LIST_LEFT_FRAC).floor();
    let top = (h * LIST_TOP_FRAC).floor();
    let right = (w * LIST_RIGHT_FRAC).floor();
    let bottom = (h * LIST_BOTTOM_FRAC).min(row_y - LIST_BTN_GAP);
    let list = Rect::new(left, top, right - left, (bottom - top).max(ROW_H));

    ServerListLayout {
        w,
        h,
        scale,
        list,
        ok,
        cancel,
    }
}

pub struct LoginServerEntry {
    pub name: String,
    pub detail: String,
}

pub struct LoginServerListWindow {
    pub servers: Vec<LoginServerEntry>,
    pub selected_index: Option<usize>,
    pub has_grf_textures: bool,
    tex_size: (f32, f32),
    win_size: (f32, f32),
    ok_size: (f32, f32),
    cancel_size: (f32, f32),
}

impl LoginServerListWindow {
    pub fn new(servers: Vec<LoginServerEntry>) -> Self {
        let selected_index = if servers.is_empty() { None } else { Some(0) };
        Self {
            servers,
            selected_index,
            has_grf_textures: false,
            tex_size: (FALLBACK_WIN_W, FALLBACK_WIN_W),
            win_size: (FALLBACK_WIN_W, FALLBACK_WIN_W),
            ok_size: (FALLBACK_BTN_W, FALLBACK_BTN_H),
            cancel_size: (FALLBACK_BTN_W, FALLBACK_BTN_H),
        }
    }

    pub fn build(&mut self, ui: &mut UiFrame) -> Vec<GameEvent> {
        let mut events = Vec::new();

        if ui.ctx.key_down
            && let Some(idx) = self.selected_index
            && idx + 1 < self.servers.len()
        {
            self.selected_index = Some(idx + 1);
        }
        if ui.ctx.key_up
            && let Some(idx) = self.selected_index
            && idx > 0
        {
            self.selected_index = Some(idx - 1);
        }

        if self.has_grf_textures {
            self.build_grf(ui, &mut events);
        } else {
            self.build_fallback(ui, &mut events);
        }

        if ui.ctx.key_enter
            && let Some(index) = self.selected_index
        {
            events.push(GameEvent::SelectLoginServer { index });
        }
        if ui.ctx.key_escape {
            events.push(GameEvent::Disconnected("User exit".to_string()));
        }

        events
    }

    fn build_grf(&mut self, ui: &mut UiFrame, events: &mut Vec<GameEvent>) {
        let layout = fit_layout(
            self.tex_size,
            self.ok_size,
            self.cancel_size,
            (ui.ctx.screen_width, ui.ctx.screen_height),
        );
        self.win_size = (layout.w, layout.h);
        let win = ui.window_account(
            LOGIN_SERVER_LIST_WINDOW_ID,
            layout.w,
            layout.h,
            layout.list.y,
        );

        let (v, i) =
            draw::quad_vertices(win.x, win.y, layout.w, layout.h, [1.0, 1.0, 1.0, WIN_ALPHA]);
        ui.draw_calls.push(DrawCall {
            vertices: v.to_vec(),
            indices: i.to_vec(),
            texture: TextureRef::Named(WIN_TEXTURE.to_string()),
        });

        let list_w = layout.list.w;
        let list_rect = Rect::new(
            win.x + layout.list.x,
            win.y + layout.list.y,
            list_w,
            layout.list.h,
        );
        let (v, i) = draw::quad_vertices(
            list_rect.x,
            list_rect.y,
            list_rect.w,
            list_rect.h,
            LIST_BG_COLOR,
        );
        ui.draw_calls.push(DrawCall {
            vertices: v.to_vec(),
            indices: i.to_vec(),
            texture: TextureRef::White,
        });

        let b = 1.0;
        for (bx, by, bw, bh) in [
            (list_rect.x, list_rect.y, list_rect.w, b),
            (list_rect.x, list_rect.y + list_rect.h - b, list_rect.w, b),
            (list_rect.x, list_rect.y, b, list_rect.h),
            (list_rect.x + list_rect.w - b, list_rect.y, b, list_rect.h),
        ] {
            let (v, i) = draw::quad_vertices(bx, by, bw, bh, LIST_BORDER_COLOR);
            ui.draw_calls.push(DrawCall {
                vertices: v.to_vec(),
                indices: i.to_vec(),
                texture: TextureRef::White,
            });
        }

        let text_color = [0.0, 0.0, 0.0, 1.0];
        for (idx, server) in self.servers.iter().enumerate() {
            let row_y = list_rect.y + ROW_PAD_TOP + idx as f32 * ROW_H;
            if row_y + ROW_H > list_rect.y + list_rect.h {
                break;
            }
            let row_rect = Rect::new(list_rect.x + 1.0, row_y, list_w - 2.0, ROW_H);
            let row = ui.interact(
                WidgetId(LOGIN_SERVER_LIST_WINDOW_ID.0 + 10 + idx as u32),
                row_rect,
            );
            if row.hovered() {
                ui.any_interactive_hovered = true;
            }
            if row.clicked() {
                self.selected_index = Some(idx);
            }

            if self.selected_index == Some(idx) {
                let (v, i) = draw::quad_vertices(
                    row_rect.x,
                    row_rect.y,
                    row_rect.w,
                    row_rect.h,
                    SELECTED_COLOR,
                );
                ui.draw_calls.push(DrawCall {
                    vertices: v.to_vec(),
                    indices: i.to_vec(),
                    texture: TextureRef::White,
                });
            }

            let text_y = row_y + ROW_H - 3.0;
            ui.text(list_rect.x + ROW_PAD_LEFT, text_y, &server.name, text_color);

            let detail_w = ui.atlas.measure_text(&server.detail);
            ui.text(
                list_rect.x + list_w - ROW_PAD_LEFT - detail_w - 2.0,
                text_y,
                &server.detail,
                text_color,
            );
        }

        let ok_rect = Rect::new(
            win.x + layout.ok.x,
            win.y + layout.ok.y,
            layout.ok.w,
            layout.ok.h,
        );
        let cancel_rect = Rect::new(
            win.x + layout.cancel.x,
            win.y + layout.cancel.y,
            layout.cancel.w,
            layout.cancel.h,
        );
        let ok = ui.button(OK_ID, ok_rect, &OK_BTN, "OK");
        let cancel = ui.button(CANCEL_ID, cancel_rect, &CANCEL_BTN, "Cancel");

        if ok.clicked()
            && let Some(index) = self.selected_index
        {
            events.push(GameEvent::SelectLoginServer { index });
        }
        if cancel.clicked() {
            events.push(GameEvent::Disconnected("User exit".to_string()));
        }
    }

    fn build_fallback(&mut self, ui: &mut UiFrame, events: &mut Vec<GameEvent>) {
        let btn_w = FALLBACK_BTN_W;
        let btn_h = FALLBACK_BTN_H;
        let win_w = FALLBACK_WIN_W;
        let list_h = self.servers.len() as f32 * ROW_H;
        let padding = 8.0;
        let title_h = 30.0;
        let win_h = title_h + list_h + padding + btn_h + padding;
        let win = ui.window_account(
            LOGIN_SERVER_LIST_WINDOW_ID,
            win_w,
            win_h,
            FALLBACK_TITLE_BAR_H,
        );

        let (v, i) = draw::quad_vertices(win.x, win.y, win.w, win_h, [0.08, 0.08, 0.12, 0.95]);
        ui.draw_calls.push(DrawCall {
            vertices: v.to_vec(),
            indices: i.to_vec(),
            texture: TextureRef::White,
        });

        let border_color = [0.4, 0.4, 0.5, 1.0];
        let b = 1.0;
        for (bx, by, bw, bh) in [
            (win.x, win.y, win.w, b),
            (win.x, win.y + win_h - b, win.w, b),
            (win.x, win.y, b, win_h),
            (win.x + win.w - b, win.y, b, win_h),
        ] {
            let (v, i) = draw::quad_vertices(bx, by, bw, bh, border_color);
            ui.draw_calls.push(DrawCall {
                vertices: v.to_vec(),
                indices: i.to_vec(),
                texture: TextureRef::White,
            });
        }

        let title = "Select Server";
        let title_w = ui.atlas.measure_text(title);
        let title_x = win.x + (win.w - title_w) / 2.0;
        let title_y = win.y + padding + ui.atlas.line_height;
        ui.text(title_x, title_y, title, [1.0, 1.0, 1.0, 1.0]);

        let list_y = win.y + title_h;
        for (idx, server) in self.servers.iter().enumerate() {
            let row_y = list_y + idx as f32 * ROW_H;
            let row_rect = Rect::new(win.x + padding, row_y, win.w - padding * 2.0, ROW_H);
            let row = ui.interact(
                WidgetId(LOGIN_SERVER_LIST_WINDOW_ID.0 + 10 + idx as u32),
                row_rect,
            );
            if row.hovered() {
                ui.any_interactive_hovered = true;
            }
            if row.clicked() {
                self.selected_index = Some(idx);
            }

            let bg_color = if self.selected_index == Some(idx) {
                [0.2, 0.2, 0.4, 1.0]
            } else if row.hovered() {
                [0.15, 0.15, 0.25, 1.0]
            } else {
                [0.0, 0.0, 0.0, 0.0]
            };
            if bg_color[3] > 0.0 {
                let (v, i) =
                    draw::quad_vertices(row_rect.x, row_rect.y, row_rect.w, row_rect.h, bg_color);
                ui.draw_calls.push(DrawCall {
                    vertices: v.to_vec(),
                    indices: i.to_vec(),
                    texture: TextureRef::White,
                });
            }

            let text_y = row_y + (ROW_H + ui.atlas.line_height) / 2.0 - 2.0;
            ui.text(
                win.x + padding + 4.0,
                text_y,
                &server.name,
                [1.0, 1.0, 1.0, 1.0],
            );

            let detail_w = ui.atlas.measure_text(&server.detail);
            ui.text(
                win.x + win.w - padding - 4.0 - detail_w,
                text_y,
                &server.detail,
                [0.7, 0.7, 0.7, 1.0],
            );
        }

        let btn_y = list_y + list_h + padding;
        let btn_spacing = 8.0;
        let total_btn_w = btn_w * 2.0 + btn_spacing;
        let btn_start_x = win.x + (win.w - total_btn_w) / 2.0;

        let ok_rect = Rect::new(btn_start_x, btn_y, btn_w, btn_h);
        let cancel_rect = Rect::new(btn_start_x + btn_w + btn_spacing, btn_y, btn_w, btn_h);
        let ok = ui.button(OK_ID, ok_rect, &OK_BTN, "OK");
        let cancel = ui.button(CANCEL_ID, cancel_rect, &CANCEL_BTN, "Cancel");

        if ok.clicked()
            && let Some(index) = self.selected_index
        {
            events.push(GameEvent::SelectLoginServer { index });
        }
        if cancel.clicked() {
            events.push(GameEvent::Disconnected("User exit".to_string()));
        }
    }
}

impl Window for LoginServerListWindow {
    fn has_grf_textures(&self) -> bool {
        self.has_grf_textures
    }
    fn set_has_grf_textures(&mut self, value: bool) {
        self.has_grf_textures = value;
    }

    fn window_size(&self) -> (f32, f32) {
        if self.has_grf_textures {
            self.win_size
        } else {
            let win_h = FALLBACK_TITLE_BAR_H
                + self.servers.len() as f32 * ROW_H
                + 8.0
                + FALLBACK_BTN_H
                + 8.0;
            (FALLBACK_WIN_W, win_h)
        }
    }

    fn set_texture_sizes(&mut self, size_fn: &dyn Fn(&str) -> Option<(u32, u32)>) {
        if let Some((w, h)) = size_fn(WIN_TEXTURE) {
            self.tex_size = (w as f32, h as f32);
            self.win_size = self.tex_size;
        }
        if let Some((w, h)) = size_fn(OK_BTN.normal) {
            self.ok_size = (w as f32, h as f32);
        }
        if let Some((w, h)) = size_fn(CANCEL_BTN.normal) {
            self.cancel_size = (w as f32, h as f32);
        }
    }

    fn grf_texture_paths() -> Vec<&'static str> {
        vec![
            OK_BTN.normal,
            OK_BTN.hover,
            OK_BTN.pressed,
            CANCEL_BTN.normal,
            CANCEL_BTN.hover,
            CANCEL_BTN.pressed,
            WIN_TEXTURE,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    fn make_servers() -> Vec<LoginServerEntry> {
        vec![
            LoginServerEntry {
                name: "Local".into(),
                detail: "127.0.0.1:6900".into(),
            },
            LoginServerEntry {
                name: "Live".into(),
                detail: "live.example.com:6900".into(),
            },
        ]
    }

    #[test]
    fn arrow_keys_navigate_and_enter_selects() {
        let mut win = LoginServerListWindow::new(make_servers());
        let mut state = StateCache::new();
        assert_eq!(win.selected_index, Some(0));

        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.key_down = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        win.build(&mut ui);
        assert_eq!(win.selected_index, Some(1));

        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.key_enter = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        let events = win.build(&mut ui);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, GameEvent::SelectLoginServer { index: 1 }))
        );
    }

    #[test]
    fn escape_exits() {
        let mut win = LoginServerListWindow::new(make_servers());
        let mut state = StateCache::new();

        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.key_escape = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        let events = win.build(&mut ui);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, GameEvent::Disconnected(_)))
        );
    }

    const BIG_TEX: (f32, f32) = (1560.0, 670.0);
    const BTN: (f32, f32) = (42.0, 20.0);
    const PARCHMENT_BG: [f32; 4] = [0.96, 0.92, 0.82, 0.35];
    const GOLD_SELECTED: [f32; 4] = [0.80, 0.66, 0.38, 0.45];
    const GOLD_HOVER: [f32; 4] = [0.80, 0.66, 0.38, 0.20];
    const BROWN_TEXT: [f32; 4] = [0.24, 0.16, 0.08, 1.0];
    const OLD_BORDER: [f32; 4] = [0.78, 0.78, 0.78, 0.6];
    const CUSTOM_BTN: (f32, f32) = (85.0, 28.0);

    fn layout_cases() -> Vec<((f32, f32), (f32, f32))> {
        vec![
            (BIG_TEX, (1920.0, 1080.0)),
            ((280.0, 200.0), (1920.0, 1080.0)),
            ((600.0, 1000.0), (1280.0, 720.0)),
            (BIG_TEX, (800.0, 600.0)),
        ]
    }

    fn inside(r: &Rect, w: f32, h: f32) -> bool {
        r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= w + 0.01 && r.y + r.h <= h + 0.01
    }

    #[test]
    fn fit_layout_shrinks_large_texture_to_screen_fraction() {
        let l = fit_layout(BIG_TEX, BTN, BTN, (1920.0, 1080.0));
        assert_eq!(l.w, 614.0);
        assert_eq!(l.h, 263.0);
        assert!(l.scale < 1.0);
    }

    #[test]
    fn fit_layout_never_upscales_small_texture() {
        let l = fit_layout((280.0, 200.0), BTN, BTN, (1920.0, 1080.0));
        assert_eq!((l.w, l.h, l.scale), (280.0, 200.0, 1.0));
    }

    #[test]
    fn fit_layout_respects_screen_height() {
        let l = fit_layout((600.0, 1000.0), BTN, BTN, (1280.0, 720.0));
        assert!(l.h <= 432.0);
        assert!((l.scale - 0.432).abs() < 0.001);
        assert!((l.w / l.h - 600.0 / 1000.0).abs() * l.h < 1.0);
    }

    #[test]
    fn fit_layout_applies_min_width() {
        let l = fit_layout(BIG_TEX, BTN, BTN, (800.0, 600.0));
        assert!(l.w == 299.0 || l.w == 300.0, "w = {}", l.w);
    }

    #[test]
    fn fit_layout_buttons_inside_window_below_list() {
        for (tex, screen) in layout_cases() {
            let l = fit_layout(tex, BTN, BTN, screen);
            assert!(inside(&l.ok, l.w, l.h), "ok outside for {tex:?}");
            assert!(inside(&l.cancel, l.w, l.h), "cancel outside for {tex:?}");
            assert!(l.ok.x + l.ok.w <= l.cancel.x, "buttons overlap for {tex:?}");
            assert!(
                l.list.y + l.list.h <= l.ok.y - LIST_BTN_GAP + 0.01,
                "list overlaps buttons for {tex:?}"
            );
        }
    }

    #[test]
    fn fit_layout_list_has_room_for_a_row() {
        for (tex, screen) in layout_cases() {
            let l = fit_layout(tex, BTN, BTN, screen);
            assert!(l.list.h >= ROW_H, "list.h {} for {tex:?}", l.list.h);
            assert!(l.list.x >= MIN_MARGIN, "list.x for {tex:?}");
            assert!(
                l.list.x + l.list.w <= l.w - MIN_MARGIN,
                "list right edge for {tex:?}"
            );
        }
    }

    #[test]
    fn fit_layout_custom_buttons_do_not_overlap() {
        for screen in [(1920.0, 1080.0), (800.0, 600.0)] {
            let l = fit_layout(BIG_TEX, (85.0, 28.0), (85.0, 28.0), screen);
            assert!(
                l.ok.x + l.ok.w + BTN_GAP <= l.cancel.x,
                "overlap at {screen:?}"
            );
            assert!(inside(&l.ok, l.w, l.h), "ok outside at {screen:?}");
            assert!(inside(&l.cancel, l.w, l.h), "cancel outside at {screen:?}");
            assert_eq!((l.ok.w, l.cancel.w), (85.0, 85.0));
        }
    }

    #[test]
    fn fit_layout_uses_each_button_texture_size() {
        let l = fit_layout(BIG_TEX, (85.0, 28.0), (70.0, 24.0), (1920.0, 1080.0));
        assert_eq!((l.ok.w, l.ok.h), (85.0, 28.0));
        assert_eq!((l.cancel.w, l.cancel.h), (70.0, 24.0));
        assert_eq!(l.ok.y + l.ok.h, l.cancel.y + l.cancel.h);
    }

    fn grf_window() -> LoginServerListWindow {
        let mut win = LoginServerListWindow::new(make_servers());
        win.has_grf_textures = true;
        win.set_texture_sizes(&|path| {
            if path == WIN_TEXTURE {
                Some((1560, 670))
            } else {
                Some((42, 20))
            }
        });
        win
    }

    fn account_ctx(w: f32, h: f32) -> UiContext {
        let mut ctx = UiContext::new(w, h);
        ctx.lock_account_windows = true;
        ctx
    }

    fn win_texture_quad(ui: &UiFrame) -> (f32, f32, f32, f32) {
        let call = ui
            .draw_calls
            .iter()
            .find(|c| matches!(&c.texture, TextureRef::Named(n) if n == WIN_TEXTURE))
            .expect("window texture drawn");
        let v = &call.vertices;
        (
            v[0].position[0],
            v[0].position[1],
            v[1].position[0] - v[0].position[0],
            v[0].color[3],
        )
    }

    #[test]
    fn build_draws_fitted_window_centered() {
        let mut win = grf_window();
        let mut state = StateCache::new();
        let mut ctx = account_ctx(1920.0, 1080.0);
        let mut ui = test_frame(&mut ctx, &mut state);
        win.build(&mut ui);
        let (x, _, w, _) = win_texture_quad(&ui);
        assert_eq!(w, 614.0);
        assert_eq!(x, ((1920.0 - 614.0) / 2.0_f32).floor());
    }

    #[test]
    fn build_list_and_frame_are_translucent() {
        let mut win = grf_window();
        let mut state = StateCache::new();
        let mut ctx = account_ctx(1920.0, 1080.0);
        let mut ui = test_frame(&mut ctx, &mut state);
        win.build(&mut ui);
        let (_, _, _, alpha) = win_texture_quad(&ui);
        assert_eq!(alpha, WIN_ALPHA);
        assert!(alpha < 1.0);
        let list_bg = ui
            .draw_calls
            .iter()
            .find(|c| matches!(c.texture, TextureRef::White) && c.vertices[0].color == PARCHMENT_BG)
            .expect("list background drawn");
        assert_eq!(list_bg.vertices[0].color[3], 0.35);
    }

    #[test]
    fn click_selects_row_in_fitted_list() {
        let mut win = grf_window();
        let mut state = StateCache::new();
        let layout = fit_layout(BIG_TEX, BTN, BTN, (1920.0, 1080.0));
        let win_x = ((1920.0 - layout.w) / 2.0).floor();
        let win_y = ((1080.0 - layout.h) / 2.0).floor();

        let mut ctx = account_ctx(1920.0, 1080.0);
        ctx.mouse_x = win_x + layout.list.x + 10.0;
        ctx.mouse_y = win_y + layout.list.y + ROW_PAD_TOP + ROW_H * 1.5;
        ctx.mouse_clicked = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        win.build(&mut ui);
        assert_eq!(win.selected_index, Some(1));
    }

    #[test]
    fn window_refits_when_screen_resizes() {
        let mut win = grf_window();
        let mut state = StateCache::new();

        let mut ctx = account_ctx(1920.0, 1080.0);
        let mut ui = test_frame(&mut ctx, &mut state);
        win.build(&mut ui);
        assert_eq!(win.window_size().0, 614.0);

        let mut ctx = account_ctx(1280.0, 720.0);
        let mut ui = test_frame(&mut ctx, &mut state);
        win.build(&mut ui);
        assert_eq!(win.window_size().0, 409.0);
    }

    #[test]
    fn build_draws_each_button_at_its_texture_size() {
        let mut win = LoginServerListWindow::new(make_servers());
        win.has_grf_textures = true;
        win.set_texture_sizes(&|path| {
            if path == WIN_TEXTURE {
                Some((1560, 670))
            } else if path == OK_BTN.normal {
                Some((85, 28))
            } else if path == CANCEL_BTN.normal {
                Some((70, 24))
            } else {
                None
            }
        });
        let mut state = StateCache::new();
        let mut ctx = account_ctx(1920.0, 1080.0);
        let mut ui = test_frame(&mut ctx, &mut state);
        ui.has_grf_textures = true;
        win.build(&mut ui);

        let quad = |name: &str| {
            let call = ui
                .draw_calls
                .iter()
                .find(|c| matches!(&c.texture, TextureRef::Named(n) if n == name))
                .expect("button drawn");
            let v = &call.vertices;
            (
                v[0].position[0],
                v[1].position[0] - v[0].position[0],
                v[2].position[1] - v[0].position[1],
            )
        };
        let (ok_x, ok_w, ok_h) = quad(OK_BTN.normal);
        let (cancel_x, cancel_w, cancel_h) = quad(CANCEL_BTN.normal);
        assert_eq!((ok_w, ok_h), (85.0, 28.0));
        assert_eq!((cancel_w, cancel_h), (70.0, 24.0));
        assert!(ok_x + ok_w <= cancel_x, "buttons overlap");
    }

    fn white_quad_with_color<'a>(ui: &'a UiFrame, color: [f32; 4]) -> Vec<&'a DrawCall> {
        ui.draw_calls
            .iter()
            .filter(|c| matches!(c.texture, TextureRef::White) && c.vertices[0].color == color)
            .collect()
    }

    fn text_calls_in_band<'a>(ui: &'a UiFrame, y0: f32, y1: f32) -> Vec<&'a DrawCall> {
        ui.draw_calls
            .iter()
            .filter(|c| {
                matches!(c.texture, TextureRef::FontAtlas)
                    && c.vertices
                        .iter()
                        .all(|v| v.position[1] >= y0 && v.position[1] <= y1)
            })
            .collect()
    }

    fn grf_window_custom_buttons() -> LoginServerListWindow {
        let mut win = LoginServerListWindow::new(make_servers());
        win.has_grf_textures = true;
        win.set_texture_sizes(&|path| {
            if path == WIN_TEXTURE {
                Some((1560, 670))
            } else {
                Some((85, 28))
            }
        });
        win
    }

    fn abs_list(screen: (f32, f32)) -> (Rect, ServerListLayout) {
        let layout = fit_layout(BIG_TEX, CUSTOM_BTN, CUSTOM_BTN, screen);
        let win_x = ((screen.0 - layout.w) / 2.0).floor();
        let win_y = ((screen.1 - layout.h) / 2.0).floor();
        let list = Rect::new(
            win_x + layout.list.x,
            win_y + layout.list.y,
            layout.list.w,
            layout.list.h,
        );
        (list, layout)
    }

    #[test]
    fn list_starts_right_of_wuxing_circle_below_title() {
        let l = fit_layout(BIG_TEX, CUSTOM_BTN, CUSTOM_BTN, (1920.0, 1080.0));
        assert_eq!(l.list.x, 245.0);
        assert_eq!(l.list.y, 36.0);
        assert_eq!(l.list.x + l.list.w, 583.0);
    }

    #[test]
    fn list_ends_inside_inner_panel_above_buttons() {
        let l = fit_layout(BIG_TEX, CUSTOM_BTN, CUSTOM_BTN, (1920.0, 1080.0));
        assert!(l.list.y + l.list.h <= 263.0 * 0.76 + 0.01);
        assert!(l.list.y + l.list.h <= l.ok.y - LIST_BTN_GAP + 0.01);
    }

    #[test]
    fn list_fractions_hold_at_every_resolution() {
        for screen in [(1920.0, 1080.0), (1280.0, 720.0), (800.0, 600.0)] {
            let l = fit_layout(BIG_TEX, CUSTOM_BTN, CUSTOM_BTN, screen);
            assert!(l.list.x >= 0.40 * l.w - 1.0, "x at {screen:?}");
            assert!(l.list.y >= 0.14 * l.h - 1.0, "y at {screen:?}");
            assert!(l.list.h >= ROW_H, "h at {screen:?}");
            assert!(inside(&l.list, l.w, l.h), "outside at {screen:?}");
        }
    }

    #[test]
    fn rows_draw_name_only() {
        let mut win = grf_window_custom_buttons();
        let mut state = StateCache::new();
        let mut ctx = account_ctx(1920.0, 1080.0);
        let mut ui = test_frame(&mut ctx, &mut state);
        ui.has_grf_textures = true;
        win.build(&mut ui);
        let (list, _) = abs_list((1920.0, 1080.0));
        let rows = text_calls_in_band(&ui, list.y, list.y + list.h);
        assert_eq!(rows.len(), 2);
        let detail_x = list.x + list.w - 30.0;
        assert!(
            rows.iter()
                .all(|c| c.vertices.iter().all(|v| v.position[0] < detail_x)),
            "text found where the detail was drawn"
        );
    }

    #[test]
    fn fallback_rows_draw_name_only() {
        let count_calls = |blank_detail: bool| {
            let mut servers = make_servers();
            if blank_detail {
                for s in &mut servers {
                    s.detail.clear();
                }
            }
            let mut win = LoginServerListWindow::new(servers);
            let mut state = StateCache::new();
            let mut ctx = account_ctx(1920.0, 1080.0);
            let mut ui = test_frame(&mut ctx, &mut state);
            win.build(&mut ui);
            let win_y = ((1080.0 - win.window_size().1) / 2.0).floor();
            let band = text_calls_in_band(
                &ui,
                win_y + FALLBACK_TITLE_BAR_H,
                win_y + FALLBACK_TITLE_BAR_H + 2.0 * ROW_H,
            )
            .len();
            let all = ui
                .draw_calls
                .iter()
                .filter(|c| matches!(c.texture, TextureRef::FontAtlas))
                .count();
            (band, all)
        };
        let with_detail = count_calls(false);
        let without_detail = count_calls(true);
        assert_eq!(with_detail.0, 2);
        assert_eq!(with_detail, without_detail);
    }

    #[test]
    fn list_uses_parchment_colors_without_border() {
        let mut win = grf_window_custom_buttons();
        let mut state = StateCache::new();
        let mut ctx = account_ctx(1920.0, 1080.0);
        let mut ui = test_frame(&mut ctx, &mut state);
        ui.has_grf_textures = true;
        win.build(&mut ui);
        assert_eq!(white_quad_with_color(&ui, PARCHMENT_BG).len(), 1);
        assert_eq!(white_quad_with_color(&ui, GOLD_SELECTED).len(), 1);
        assert!(white_quad_with_color(&ui, OLD_BORDER).is_empty());
    }

    #[test]
    fn hovered_row_is_highlighted_in_gold() {
        let mut win = grf_window_custom_buttons();
        let mut state = StateCache::new();
        let (list, _) = abs_list((1920.0, 1080.0));
        let row1_y = list.y + ROW_PAD_TOP + ROW_H;

        let mut ctx = account_ctx(1920.0, 1080.0);
        ctx.mouse_x = list.x + 10.0;
        ctx.mouse_y = row1_y + ROW_H / 2.0;
        let mut ui = test_frame(&mut ctx, &mut state);
        ui.has_grf_textures = true;
        win.build(&mut ui);

        assert_eq!(win.selected_index, Some(0));
        let hover = white_quad_with_color(&ui, GOLD_HOVER);
        assert_eq!(hover.len(), 1);
        assert_eq!(hover[0].vertices[0].position[1], row1_y);
        let row1_text = text_calls_in_band(&ui, row1_y, row1_y + ROW_H);
        assert_eq!(row1_text.len(), 1);
        assert!(row1_text[0].vertices.iter().all(|v| v.color == BROWN_TEXT));
    }

    #[test]
    fn fallback_window_size_unchanged() {
        let win = LoginServerListWindow::new(make_servers());
        let expected_h = FALLBACK_TITLE_BAR_H + 2.0 * ROW_H + 8.0 + FALLBACK_BTN_H + 8.0;
        assert_eq!(win.window_size(), (280.0, expected_h));
    }
}
