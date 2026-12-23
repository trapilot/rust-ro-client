use crate::App;
use crate::config::Config;
use models::enums::EnumWithMaskValueU16;
use models::enums::cell::CellType;
use ragnarok_formats::gat::{GatCell, GatFile};
use ragnarok_game::app_state::AppState;
use ragnarok_network::session::Session;
use ragnarok_network::{NetworkCommand, build_request_move_packet};
use tokio::sync::mpsc;

const PACKETVER: u32 = 20111102;
const ACCOUNT_ID: u32 = 2_000_000;
const CHAR_ID: u32 = 150_000;
const SPAWN: (u16, u16) = (50, 50);

fn flat_gat() -> GatFile {
    GatFile {
        version: (1, 2),
        width: 100,
        height: 100,
        cells: (0..100 * 100)
            .map(|_| GatCell {
                height_sw: 0.0,
                height_se: 0.0,
                height_nw: 0.0,
                height_ne: 0.0,
                cell_flags: CellType::Walkable.as_flag(),
            })
            .collect(),
    }
}

fn app_after_accept_enter() -> (App, mpsc::UnboundedReceiver<NetworkCommand>) {
    let mut app = App::new(Config::default());
    let (tx, rx) = mpsc::unbounded_channel();
    app.channel.cmd_tx = Some(tx);
    app.active_packetver = PACKETVER;
    app.game.session.app_state = AppState::InGame;
    let mut session = Session::new(PACKETVER);
    session.account_id = ACCOUNT_ID;
    session.char_id = CHAR_ID;
    session.map_name = "prt_fild03.gat".to_string();
    app.game.session.login_session = Some(session);
    app.game.session.gat = Some(flat_gat());
    app.handle_map_entered(SPAWN.0, SPAWN.1, 0);
    (app, rx)
}

fn sent_packets(rx: &mut mpsc::UnboundedReceiver<NetworkCommand>) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    while let Ok(cmd) = rx.try_recv() {
        if let NetworkCommand::SendPacket(bytes) = cmd {
            out.push(bytes);
        }
    }
    out
}

#[test]
fn ground_click_after_login_sends_move() {
    let (mut app, mut rx) = app_after_accept_enter();
    sent_packets(&mut rx);

    app.handle_left_click_at(Some((60, 50)));

    assert_eq!(
        sent_packets(&mut rx),
        vec![build_request_move_packet(60, 50, PACKETVER)]
    );
}
