use crate::helper::window_chrome::{
    SYS_BASE_OFF_TEX, SYS_BASE_ON_TEX, TITLEBAR_TEX, draw_container, draw_sys_button,
    draw_titlebar, text_color,
};
use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::event::GameEvent;
use ragnarok_game::mentorship::{MentorshipAction, MentorshipMember, MentorshipRole};
use ragnarok_ui::frame::{UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub const MENTORSHIP_WINDOW_ID: WidgetId = WidgetId(6500);
const CLOSE_BTN_ID: WidgetId = WidgetId(6501);
const LEAVE_BTN_BASE: u32 = 6510;
const TRANSFER_BTN_BASE: u32 = 6520;

const CLOSE_OFF_TEX: &str = ragnarok_resources::ui::basic::SYS_CLOSE_OFF;
const CLOSE_ON_TEX: &str = ragnarok_resources::ui::basic::SYS_CLOSE_ON;

pub const MAX_ROWS: usize = 10;
const WIN_X: f32 = 280.0;
const WIN_Y: f32 = 160.0;
const WIN_W: f32 = 360.0;
const TITLE_H: f32 = 17.0;
const ROW_H: f32 = 22.0;
const PAD: f32 = 8.0;
const CLOSE_BTN_SIZE: f32 = 11.0;
const NAME_X: f32 = 46.0;
const STATUS_X: f32 = 150.0;
const BTN_H: f32 = 18.0;
const LEAVE_BTN_W: f32 = 60.0;
const TRANSFER_BTN_W: f32 = 80.0;
const BTN_GAP: f32 = 4.0;

const WIN_H: f32 = TITLE_H + PAD + MAX_ROWS as f32 * ROW_H + PAD;

#[derive(Debug, PartialEq, Eq)]
struct MentorshipRow {
    role: &'static str,
    name: String,
    status: String,
    leave_label: &'static str,
    can_transfer: bool,
}

fn rows(members: &[MentorshipMember]) -> Vec<MentorshipRow> {
    members
        .iter()
        .take(MAX_ROWS)
        .map(|member| {
            let is_disciple = member.role == MentorshipRole::Disciple;
            MentorshipRow {
                role: if is_disciple {
                    "Đệ tử"
                } else {
                    "Sư phụ"
                },
                name: member.name.clone(),
                status: if member.online {
                    format!("Cấp {}", member.level)
                } else {
                    "Offline".to_string()
                },
                leave_label: if is_disciple { "Khai trừ" } else { "Rời" },
                can_transfer: is_disciple && member.online,
            }
        })
        .collect()
}

fn row_y(y: f32, index: usize) -> f32 {
    y + TITLE_H + PAD + index as f32 * ROW_H
}

fn leave_rect(x: f32, y: f32, index: usize) -> Rect {
    Rect::new(
        x + WIN_W - PAD - LEAVE_BTN_W,
        row_y(y, index),
        LEAVE_BTN_W,
        BTN_H,
    )
}

fn transfer_rect(x: f32, y: f32, index: usize) -> Rect {
    Rect::new(
        leave_rect(x, y, index).x - BTN_GAP - TRANSFER_BTN_W,
        row_y(y, index),
        TRANSFER_BTN_W,
        BTN_H,
    )
}

#[derive(Default)]
pub struct MentorshipWindow {
    has_grf_textures: bool,
    open: bool,
}

impl MentorshipWindow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub fn close(&mut self) {
        self.open = false;
    }
}

impl Window for MentorshipWindow {
    fn has_grf_textures(&self) -> bool {
        self.has_grf_textures
    }
    fn set_has_grf_textures(&mut self, value: bool) {
        self.has_grf_textures = value;
    }
    fn window_size(&self) -> (f32, f32) {
        (WIN_W, WIN_H)
    }
    fn grf_texture_paths() -> Vec<&'static str> {
        vec![
            TITLEBAR_TEX,
            SYS_BASE_OFF_TEX,
            SYS_BASE_ON_TEX,
            CLOSE_OFF_TEX,
            CLOSE_ON_TEX,
        ]
    }
}

impl InGameWindow for MentorshipWindow {
    fn wants_escape(&self, _ctx: &BuildCtx) -> bool {
        self.is_open()
    }

    fn on_escape(&mut self, _ctx: &mut BuildCtx) -> Vec<GameEvent> {
        self.close();
        Vec::new()
    }

    fn build(&mut self, ui: &mut UiFrame, ctx: &mut BuildCtx) -> Vec<GameEvent> {
        if !self.open {
            return Vec::new();
        }
        let mut events = Vec::new();

        let prev_grf = ui.has_grf_textures;
        ui.has_grf_textures = self.has_grf_textures;
        let grf = self.has_grf_textures;
        let tc = text_color(grf);

        let win = ui.window_at(MENTORSHIP_WINDOW_ID, WIN_W, WIN_H, TITLE_H, WIN_X, WIN_Y);
        let (x, y) = (win.x, win.y);
        ui.interact(MENTORSHIP_WINDOW_ID, Rect::new(x, y, WIN_W, WIN_H));

        draw_titlebar(ui, x, y, WIN_W, TITLE_H, grf);
        ui.text(x + 16.0, y + TITLE_H - 3.0, "Sư đồ", tc);

        let close_rect = Rect::new(
            x + WIN_W - CLOSE_BTN_SIZE - 3.0,
            y + (TITLE_H - CLOSE_BTN_SIZE) / 2.0,
            CLOSE_BTN_SIZE,
            CLOSE_BTN_SIZE,
        );
        let close_resp = ui.interact(CLOSE_BTN_ID, close_rect);
        if close_resp.hovered() {
            ui.any_interactive_hovered = true;
        }
        draw_sys_button(
            ui,
            close_rect,
            (CLOSE_BTN_SIZE, CLOSE_BTN_SIZE),
            close_resp.hovered(),
            grf,
            CLOSE_ON_TEX,
            CLOSE_OFF_TEX,
            Some('x'),
        );
        if close_resp.clicked() {
            self.close();
            ui.has_grf_textures = prev_grf;
            return events;
        }

        draw_container(ui, x, y + TITLE_H, WIN_W, WIN_H - TITLE_H, grf);

        let members = &ctx.character.mentorship;
        if members.is_empty() {
            ui.text(x + PAD, row_y(y, 0) + 13.0, "Chưa có sư đồ.", tc);
        }
        for (i, (member, row)) in members.iter().zip(rows(members)).enumerate() {
            let text_y = row_y(y, i) + 13.0;
            ui.text(x + PAD, text_y, row.role, tc);
            ui.text(x + NAME_X, text_y, &row.name, tc);
            ui.text(x + STATUS_X, text_y, &row.status, tc);
            if row.can_transfer
                && ui
                    .text_button(
                        WidgetId(TRANSFER_BTN_BASE + i as u32),
                        transfer_rect(x, y, i),
                        "Truyền công",
                    )
                    .clicked()
            {
                events.push(GameEvent::RequestMentorship {
                    action: MentorshipAction::Transfer,
                    target_id: member.char_id,
                });
            }
            if ui
                .text_button(
                    WidgetId(LEAVE_BTN_BASE + i as u32),
                    leave_rect(x, y, i),
                    row.leave_label,
                )
                .clicked()
            {
                events.push(GameEvent::ConfirmLeaveMentorship {
                    target_id: member.char_id,
                    name: member.name.clone(),
                });
            }
        }

        ui.has_grf_textures = prev_grf;
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ragnarok_game::character::Character;
    use ragnarok_game::data_table::DataTable;
    use ragnarok_game::mentorship::MentorshipRole;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    fn member(char_id: u32, role: MentorshipRole, online: bool) -> MentorshipMember {
        MentorshipMember {
            char_id,
            role,
            level: if online { 60 } else { 0 },
            online,
            name: format!("member{char_id}"),
        }
    }

    fn trio() -> Vec<MentorshipMember> {
        vec![
            member(1, MentorshipRole::Mentor, true),
            member(2, MentorshipRole::Disciple, true),
            member(3, MentorshipRole::Disciple, false),
        ]
    }

    fn click(members: Vec<MentorshipMember>, at: Rect) -> Vec<GameEvent> {
        let mut character = Character::new();
        character.mentorship = members;
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = at.x + at.w / 2.0;
        ctx.mouse_y = at.y + at.h / 2.0;
        ctx.mouse_clicked = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        let mut window = MentorshipWindow::new();
        window.toggle();
        window.build(&mut ui, &mut build_ctx)
    }

    #[test]
    fn mentorship_window_rows_show_role_status_and_buttons() {
        let row = |role, id: u32, status: &str, leave_label, can_transfer| MentorshipRow {
            role,
            name: format!("member{id}"),
            status: status.to_string(),
            leave_label,
            can_transfer,
        };
        assert_eq!(rows(&[]), Vec::new());
        assert_eq!(
            rows(&trio()),
            vec![
                row("Sư phụ", 1, "Cấp 60", "Rời", false),
                row("Đệ tử", 2, "Cấp 60", "Khai trừ", true),
                row("Đệ tử", 3, "Offline", "Khai trừ", false),
            ]
        );
        let crowd: Vec<_> = (1..=12)
            .map(|id| member(id, MentorshipRole::Disciple, true))
            .collect();
        assert_eq!(rows(&crowd).len(), MAX_ROWS);
    }

    #[test]
    fn mentorship_window_buttons_emit_events() {
        for (index, id) in [(0, 1u32), (1, 2), (2, 3)] {
            let events = click(trio(), leave_rect(WIN_X, WIN_Y, index));
            assert!(
                matches!(
                    events.as_slice(),
                    [GameEvent::ConfirmLeaveMentorship { target_id, name }]
                        if *target_id == id && *name == format!("member{id}")
                ),
                "row {index}: {events:?}"
            );
        }
        let events = click(trio(), transfer_rect(WIN_X, WIN_Y, 1));
        assert!(
            matches!(
                events.as_slice(),
                [GameEvent::RequestMentorship {
                    action: ragnarok_game::mentorship::MentorshipAction::Transfer,
                    target_id: 2
                }]
            ),
            "{events:?}"
        );
        for index in [0, 2] {
            let events = click(trio(), transfer_rect(WIN_X, WIN_Y, index));
            assert!(events.is_empty(), "row {index}: {events:?}");
        }
        assert!(click(Vec::new(), leave_rect(WIN_X, WIN_Y, 0)).is_empty());
    }

    #[test]
    fn mentorship_window_opens_and_closes() {
        let mut window = MentorshipWindow::new();
        assert!(!window.is_open());
        window.toggle();
        assert!(window.is_open());
        window.close();
        assert!(!window.is_open());
    }
}
