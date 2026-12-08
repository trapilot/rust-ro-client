use crate::App;
use ragnarok_game::event::GameEvent;
use ragnarok_game::mentorship::{MentorshipAction, MentorshipMember, result_message};
use ragnarok_network::build_mentorship_packet;

impl App {
    pub(super) fn handle_mentorship_invited(
        &mut self,
        action: MentorshipAction,
        inviter_id: u32,
        name: String,
    ) {
        let message = match action {
            MentorshipAction::TakeDisciple => format!("{name} muốn nhận bạn làm đệ tử. Đồng ý?"),
            MentorshipAction::AskForMentor => format!("{name} muốn bái bạn làm sư phụ. Đồng ý?"),
            MentorshipAction::Transfer => format!("{name} muốn truyền công cho bạn. Đồng ý?"),
            MentorshipAction::List | MentorshipAction::Leave => return,
        };
        self.game
            .arm_confirm(&mut self.windows, &message, move |accept| {
                Some(GameEvent::RespondMentorshipInvite {
                    action,
                    inviter_id,
                    accept,
                })
            });
    }

    pub(super) fn handle_mentorship_result(&mut self, result: u8, name: &str) {
        if let Some(message) = result_message(result, name) {
            self.windows.chat_window.add_system(message);
        }
    }

    pub(super) fn handle_mentorship_list(&mut self, members: Vec<MentorshipMember>) {
        self.game.character.mentorship = members;
    }

    pub(super) fn handle_confirm_leave_mentorship(&mut self, target_id: u32, name: &str) {
        let message = format!("Kết thúc quan hệ sư đồ với {name}?");
        self.game
            .arm_confirm(&mut self.windows, &message, move |accept| {
                accept.then_some(GameEvent::RequestMentorship {
                    action: MentorshipAction::Leave,
                    target_id,
                })
            });
    }

    pub(super) fn toggle_mentorship_window(&mut self) {
        self.windows.mentorship_window.toggle();
        if self.windows.mentorship_window.is_open() {
            self.channel
                .send_packet(build_mentorship_packet(MentorshipAction::List.to_u8(), 0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use ragnarok_game::event::GameEvent;
    use ragnarok_game::mentorship::MentorshipRole;
    use ragnarok_network::NetworkCommand;
    use ragnarok_ui_component::game::confirm_dialog::ConfirmResult;

    fn app() -> App {
        App::new(Config::default())
    }

    fn message(app: &App) -> &str {
        app.windows
            .confirm_dialog
            .state
            .as_ref()
            .map(|state| state.message.as_str())
            .unwrap_or("")
    }

    #[test]
    fn mentorship_invite_confirm() {
        for (action, text) in [
            (
                MentorshipAction::TakeDisciple,
                "An muốn nhận bạn làm đệ tử. Đồng ý?",
            ),
            (
                MentorshipAction::AskForMentor,
                "An muốn bái bạn làm sư phụ. Đồng ý?",
            ),
            (
                MentorshipAction::Transfer,
                "An muốn truyền công cho bạn. Đồng ý?",
            ),
        ] {
            for (button, expected) in [(ConfirmResult::Ok, true), (ConfirmResult::Cancel, false)] {
                let mut app = app();
                app.handle_mentorship_invited(action, 150000, "An".to_string());
                assert_eq!(message(&app), text);
                let event = app.game.pending_confirms.dispatch(button);
                assert!(
                    matches!(
                        event,
                        Some(GameEvent::RespondMentorshipInvite {
                            action: sent,
                            inviter_id: 150000,
                            accept,
                        }) if sent == action && accept == expected
                    ),
                    "{action:?} {expected}: {event:?}"
                );
            }
        }
    }

    #[test]
    fn mentorship_leave_confirm() {
        let mut app = app();
        app.handle_confirm_leave_mentorship(150001, "An");
        assert_eq!(message(&app), "Kết thúc quan hệ sư đồ với An?");
        let event = app.game.pending_confirms.dispatch(ConfirmResult::Ok);
        assert!(
            matches!(
                event,
                Some(GameEvent::RequestMentorship {
                    action: MentorshipAction::Leave,
                    target_id: 150001
                })
            ),
            "{event:?}"
        );

        app.handle_confirm_leave_mentorship(150001, "An");
        assert!(
            app.game
                .pending_confirms
                .dispatch(ConfirmResult::Cancel)
                .is_none()
        );
    }

    #[test]
    fn mentorship_window_opening_requests_the_list() {
        let mut app = app();
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
        app.channel.cmd_tx = Some(sender);

        app.toggle_mentorship_window();
        assert!(app.windows.mentorship_window.is_open());
        let Ok(NetworkCommand::SendPacket(packet)) = receiver.try_recv() else {
            panic!("no list request sent");
        };
        assert_eq!(packet, [0x06, 0x7a, 0, 0, 0, 0, 0]);

        app.toggle_mentorship_window();
        assert!(!app.windows.mentorship_window.is_open());
        assert!(receiver.try_recv().is_err());
    }

    #[test]
    fn mentorship_window_gets_the_list_and_results_reach_chat() {
        let mut app = app();
        let member = MentorshipMember {
            char_id: 150001,
            role: MentorshipRole::Disciple,
            level: 12,
            online: true,
            name: "An".to_string(),
        };
        app.handle_mentorship_list(vec![member.clone()]);
        assert_eq!(app.game.character.mentorship, [member]);

        let before = app.windows.chat_window.messages.len();
        app.handle_mentorship_result(99, "An");
        assert_eq!(app.windows.chat_window.messages.len(), before);
        app.handle_mentorship_result(13, "An");
        assert_eq!(app.windows.chat_window.messages.len(), before + 1);
    }

    #[test]
    fn mentorship_window_is_registered() {
        use crate::ui::windows::REGISTRY;
        use ragnarok_ui_component::game::mentorship_window::MENTORSHIP_WINDOW_ID;
        assert!(REGISTRY.iter().any(|(id, _)| *id == MENTORSHIP_WINDOW_ID));
    }
}
