use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::event::GameEvent;
use ragnarok_game::mentorship::MentorshipMember;
use ragnarok_ui::frame::{UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub const MENTORSHIP_WINDOW_ID: WidgetId = WidgetId(6500);

pub const MAX_ROWS: usize = 10;
const WIN_X: f32 = 280.0;
const WIN_Y: f32 = 160.0;

#[derive(Debug, PartialEq, Eq)]
struct MentorshipRow {
    role: &'static str,
    name: String,
    status: String,
    leave_label: &'static str,
    can_transfer: bool,
}

fn rows(_members: &[MentorshipMember]) -> Vec<MentorshipRow> {
    Vec::new()
}

fn leave_rect(_x: f32, _y: f32, _index: usize) -> Rect {
    Rect::new(0.0, 0.0, 0.0, 0.0)
}

fn transfer_rect(_x: f32, _y: f32, _index: usize) -> Rect {
    Rect::new(0.0, 0.0, 0.0, 0.0)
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

    pub fn toggle(&mut self) {}

    pub fn close(&mut self) {}
}

impl Window for MentorshipWindow {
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

impl InGameWindow for MentorshipWindow {
    fn build(&mut self, _ui: &mut UiFrame, _ctx: &mut BuildCtx) -> Vec<GameEvent> {
        Vec::new()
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
