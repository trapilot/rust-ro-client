use super::preload_window;
use crate::App;
use ragnarok_game::app_state::AppState;
use ragnarok_network::session::Session;
use ragnarok_ui_component::account::server_list_window::ServerListWindow;

/// Index of the character server to connect to after login.
pub(crate) fn pick_char_server(
    _servers: &[ragnarok_game::event::ServerInfo],
    _preferred: Option<&str>,
) -> Option<usize> {
    todo!()
}

impl App {
    pub(crate) fn handle_select_login_server(&mut self, _index: usize) {
        todo!()
    }

    pub(crate) fn handle_back_to_login_server_select(&mut self) {
        todo!()
    }

    pub(crate) fn handle_back_to_login(&mut self) {
        self.game.session.app_state = AppState::Login;
        self.server_list_window = None;
        self.char_select_window = None;
        self.char_create_window = None;
        self.account_anims.clear();
        self.game.session.login_session = None;
        self.windows.system_menu.open = false;
        self.channel
            .send_cmd(ragnarok_network::NetworkCommand::Disconnect);
    }

    pub(super) fn handle_login_accepted(
        &mut self,
        account_id: u32,
        login_id1: i32,
        login_id2: u32,
        sex: u8,
        servers: Vec<ragnarok_game::event::ServerInfo>,
    ) {
        tracing::info!("Login accepted, {} server(s)", servers.len());
        let mut session = Session::new(self.active_packetver);
        session.store_login(account_id, login_id1, login_id2, sex);
        self.game.session.login_session = Some(session);
        let mut server_win = ServerListWindow::new(servers);
        if let (Some(grf), Some(renderer)) = (&self.grf, &mut self.renderer) {
            preload_window(&mut server_win, renderer, grf);
        }
        self.server_list_window = Some(server_win);
        self.account_dialog.dismiss();
        self.game.session.app_state = AppState::ServerSelect;
    }

    pub(super) fn handle_login_refused(&mut self, error_code: u8) {
        let msg = match error_code {
            0 => "Unregistered ID",
            1 => "Incorrect Password",
            2 => "ID expired",
            3 => "Rejected from server",
            4 => "Blocked by GM",
            5 => "Not latest client",
            6 => "Banned",
            _ => "Unknown error",
        };
        self.account_dialog.show(msg, false, |_| {});
    }

    pub(super) fn handle_char_server_connect_refused(&mut self, error_code: u8) {
        let msg = match error_code {
            0 => "Rejected from server",
            1 => "ID mismatch",
            _ => "Cannot connect to character server",
        };
        self.account_dialog.show(msg, false, |_| {});
        self.game.session.app_state = AppState::ServerSelect;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, LoginServer};
    use ragnarok_game::event::{CharacterInfo, GameEvent, ServerInfo};

    fn server_info(name: &str, ip: u32, port: i16) -> ServerInfo {
        ServerInfo {
            ip,
            port,
            name: name.to_string(),
            user_count: 0,
        }
    }

    fn two_server_config() -> Config {
        let mut config = Config::default();
        config.login_servers.push(LoginServer {
            name: "Second".to_string(),
            port: 6901,
            ..LoginServer::default()
        });
        config
    }

    fn character() -> CharacterInfo {
        CharacterInfo {
            gid: 1,
            name: "Knight".into(),
            class: 7,
            base_level: 50,
            base_exp: 0,
            job_level: 42,
            map: "prontera".into(),
            slot: 0,
            head: 1,
            hair_color: 0,
            weapon: 2,
            head_top: 0,
            head_mid: 0,
            head_bottom: 0,
            shield: 0,
            sex: 1,
            hp: 1,
            max_hp: 1,
            sp: 1,
            max_sp: 1,
            str: 1,
            agi: 1,
            vit: 1,
            int: 1,
            dex: 1,
            luk: 1,
            effect_state: 0,
            zeny: 0,
            delete_date: 0,
        }
    }

    #[test]
    fn account_flow_starts_on_server_select_with_one_server() {
        let mut app = App::new(Config::default());

        app.setup_initial_screen();

        assert_eq!(app.game.session.app_state, AppState::LoginServerSelect);
        assert!(app.login_server_list_window.is_some());
    }

    #[test]
    fn account_flow_select_server_then_login() {
        let mut app = App::new(two_server_config());
        app.setup_initial_screen();

        app.handle_select_login_server(1);

        assert_eq!(app.game.session.app_state, AppState::Login);
        assert_eq!(app.selected_login_server, 1);
        assert!(app.login_server_list_window.is_none());
    }

    #[test]
    fn account_flow_escape_on_login_returns_to_server_select() {
        use ragnarok_ui::context::UiContext;
        use ragnarok_ui::state::StateCache;
        use ragnarok_ui::test_support::test_frame;

        let mut ctx = UiContext::new(1024.0, 768.0);
        ctx.key_escape = true;
        let mut state = StateCache::new();
        let mut ui = test_frame(&mut ctx, &mut state);
        let events =
            ragnarok_ui_component::account::login_window::LoginWindow::new().build(&mut ui);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, GameEvent::BackToLoginServerSelect))
        );

        let mut app = App::new(two_server_config());
        app.setup_initial_screen();
        app.handle_select_login_server(1);
        app.handle_back_to_login_server_select();

        assert_eq!(app.game.session.app_state, AppState::LoginServerSelect);
        let window = app.login_server_list_window.as_ref().expect("rebuilt");
        assert_eq!(window.selected_index, Some(1));
    }

    #[test]
    fn pick_char_server_prefers_configured_name() {
        let servers = [server_info("A", 1, 1), server_info("B", 2, 2)];

        assert_eq!(pick_char_server(&servers, Some("B")), Some(1));
        assert_eq!(pick_char_server(&servers, Some("X")), Some(0));
        assert_eq!(pick_char_server(&servers, None), Some(0));
        assert_eq!(pick_char_server(&[], Some("A")), None);
    }

    #[test]
    fn account_flow_login_connects_char_server_directly() {
        let mut app = App::new(Config::default());
        app.setup_initial_screen();
        app.handle_select_login_server(0);
        let ip = u32::from_le_bytes([127, 0, 0, 1]);

        app.handle_login_accepted(2_000_000, 11, 22, 1, vec![server_info("Char", ip, 6121)]);

        assert_eq!(app.game.session.app_state, AppState::Login);
        let session = app.game.session.login_session.as_ref().expect("session");
        assert_eq!(session.char_server_addr.as_deref(), Some("127.0.0.1:6121"));

        app.handle_character_list_received(vec![character()], 20);
        assert_eq!(app.game.session.app_state, AppState::CharacterSelect);
        assert!(app.char_select_window.is_some());
    }

    #[test]
    fn account_flow_login_without_char_server_shows_error() {
        let mut app = App::new(Config::default());
        app.setup_initial_screen();
        app.handle_select_login_server(0);

        app.handle_login_accepted(2_000_000, 11, 22, 1, Vec::new());

        assert!(app.account_dialog.state.is_some());
        assert!(app.game.session.login_session.is_none());
        assert_eq!(app.game.session.app_state, AppState::Login);
    }

    #[test]
    fn char_select_escape_returns_to_login() {
        let mut app = App::new(Config::default());
        app.setup_initial_screen();
        app.handle_select_login_server(0);
        app.handle_login_accepted(
            2_000_000,
            11,
            22,
            1,
            vec![server_info(
                "Char",
                u32::from_le_bytes([127, 0, 0, 1]),
                6121,
            )],
        );
        app.handle_character_list_received(vec![character()], 20);

        app.handle_back_to_login();

        assert_eq!(app.game.session.app_state, AppState::Login);
        assert!(app.char_select_window.is_none());
        assert!(app.game.session.login_session.is_none());
    }

    #[test]
    fn char_server_refused_keeps_current_account_screen() {
        let mut app = App::new(Config::default());
        app.game.session.app_state = AppState::CharacterSelect;
        app.handle_char_server_connect_refused(0);
        assert_eq!(app.game.session.app_state, AppState::CharacterSelect);

        app.game.session.app_state = AppState::Login;
        app.handle_char_server_connect_refused(0);
        assert_eq!(app.game.session.app_state, AppState::Login);
    }
}
