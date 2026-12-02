#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppState {
    LoginServerSelect,
    Login,
    CharacterSelect,
    CharacterCreate,
    InGame,
}
