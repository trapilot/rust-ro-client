use serde::{Deserialize, Serialize};

use crate::App;
use crate::config::Config;
use crate::game_state::SessionState;
use ragnarok_game::app_state::AppState;
use ragnarok_renderer::camera::SavedCameraView;

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct StoredCameraView {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl Default for StoredCameraView {
    fn default() -> Self {
        SavedCameraView::default().into()
    }
}

impl From<SavedCameraView> for StoredCameraView {
    fn from(view: SavedCameraView) -> Self {
        let defaults = SavedCameraView::default();
        Self {
            yaw: finite_or(view.yaw, defaults.yaw),
            pitch: finite_or(view.pitch, defaults.pitch),
            distance: finite_or(view.distance, defaults.distance),
        }
    }
}

impl StoredCameraView {
    pub fn to_saved(self) -> SavedCameraView {
        let defaults = SavedCameraView::default();
        SavedCameraView {
            yaw: finite_or(self.yaw, defaults.yaw),
            pitch: finite_or(self.pitch, defaults.pitch),
            distance: finite_or(self.distance, defaults.distance),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(default)]
pub struct CharacterCameraViews {
    pub outdoor: StoredCameraView,
    pub indoor: StoredCameraView,
}

pub fn character_key(host: &str, port: u16, char_id: u32) -> String {
    format!("{host}:{port}#{char_id}")
}

pub fn views_on_leave(
    outdoor: SavedCameraView,
    indoor: SavedCameraView,
    current: Option<SavedCameraView>,
    indoor_now: bool,
) -> CharacterCameraViews {
    let mut views = CharacterCameraViews {
        outdoor: outdoor.into(),
        indoor: indoor.into(),
    };
    if let Some(current) = current {
        if indoor_now {
            views.indoor = current.into();
        } else {
            views.outdoor = current.into();
        }
    }
    views
}

pub fn views_for(config: &Config, key: &str) -> CharacterCameraViews {
    config
        .character_cameras
        .get(key)
        .copied()
        .unwrap_or_default()
}

pub fn camera_for_map_enter(
    session: &mut SessionState,
    leaving: SavedCameraView,
    was_indoor: bool,
    indoor: bool,
) -> SavedCameraView {
    if session.camera_restore_pending {
        session.camera_restore_pending = false;
    } else if was_indoor {
        session.saved_camera_indoor = leaving;
    } else {
        session.saved_camera_outdoor = leaving;
    }
    if indoor {
        session.saved_camera_indoor
    } else {
        session.saved_camera_outdoor
    }
}

impl App {
    fn character_camera_key(&self, char_id: u32) -> Option<String> {
        let server = self.config.login_servers.get(self.selected_login_server)?;
        Some(character_key(&server.host, server.port, char_id))
    }

    pub(crate) fn store_character_camera(&mut self) {
        if self.game.session.app_state != AppState::InGame {
            return;
        }
        let Some(char_id) = self
            .game
            .session
            .login_session
            .as_ref()
            .map(|session| session.char_id)
            .filter(|&char_id| char_id != 0)
        else {
            return;
        };
        let Some(key) = self.character_camera_key(char_id) else {
            return;
        };
        let session = &self.game.session;
        let current = session
            .current_map
            .as_ref()
            .and(self.renderer.as_ref())
            .map(|renderer| renderer.camera.saved_view());
        let views = views_on_leave(
            session.saved_camera_outdoor,
            session.saved_camera_indoor,
            current,
            session.camera_locked,
        );
        self.config.character_cameras.insert(key, views);
    }

    pub(crate) fn load_character_camera(&mut self, char_id: u32) {
        let views = self
            .character_camera_key(char_id)
            .map(|key| views_for(&self.config, &key))
            .unwrap_or_default();
        let session = &mut self.game.session;
        session.saved_camera_outdoor = views.outdoor.to_saved();
        session.saved_camera_indoor = views.indoor.to_saved();
        session.camera_restore_pending = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(yaw: f32, pitch: f32, distance: f32) -> SavedCameraView {
        SavedCameraView {
            yaw,
            pitch,
            distance,
        }
    }

    fn assert_view(actual: SavedCameraView, expected: SavedCameraView) {
        assert_eq!(
            (actual.yaw, actual.pitch, actual.distance),
            (expected.yaw, expected.pitch, expected.distance)
        );
    }

    fn stored(yaw: f32, pitch: f32, distance: f32) -> StoredCameraView {
        view(yaw, pitch, distance).into()
    }

    #[test]
    fn stored_view_round_trips() {
        let original = view(0.5, 0.3, 12.0);
        assert_view(StoredCameraView::from(original).to_saved(), original);
    }

    #[test]
    fn non_finite_fields_fall_back_to_default() {
        let defaults = SavedCameraView::default();
        let broken = StoredCameraView {
            yaw: f32::NAN,
            pitch: 0.7,
            distance: f32::INFINITY,
        };
        assert_view(
            broken.to_saved(),
            view(defaults.yaw, 0.7, defaults.distance),
        );
    }

    #[test]
    fn non_finite_live_camera_never_reaches_the_file() {
        let stored = StoredCameraView::from(view(f32::NAN, 0.4, f32::NEG_INFINITY));
        assert!(stored.yaw.is_finite() && stored.distance.is_finite());
        assert_eq!(stored.pitch, 0.4);
        assert!(
            serde_json::to_string(&stored)
                .unwrap()
                .find("null")
                .is_none()
        );
    }

    #[test]
    fn missing_fields_deserialize_to_default() {
        let empty: CharacterCameraViews = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, CharacterCameraViews::default());

        let partial: CharacterCameraViews =
            serde_json::from_str(r#"{"outdoor":{"yaw":1.5}}"#).unwrap();
        let defaults = StoredCameraView::default();
        assert_eq!(partial.outdoor.yaw, 1.5);
        assert_eq!(partial.outdoor.pitch, defaults.pitch);
        assert_eq!(partial.outdoor.distance, defaults.distance);
        assert_eq!(partial.indoor, defaults);
    }

    #[test]
    fn character_key_is_unique_per_server_and_char() {
        assert_eq!(
            character_key("127.0.0.1", 6900, 150001),
            "127.0.0.1:6900#150001"
        );
        assert_ne!(
            character_key("127.0.0.1", 6900, 150001),
            character_key("127.0.0.1", 6900, 150002)
        );
        assert_ne!(
            character_key("127.0.0.1", 6900, 150001),
            character_key("10.0.0.1", 6900, 150001)
        );
        assert_ne!(
            character_key("127.0.0.1", 6900, 150001),
            character_key("127.0.0.1", 6901, 150001)
        );
    }

    #[test]
    fn leave_outdoor_overwrites_outdoor_slot_only() {
        let (out, ind, now) = (
            view(1.0, 0.5, 20.0),
            view(2.0, 0.6, 15.0),
            view(3.0, 0.7, 25.0),
        );
        let result = views_on_leave(out, ind, Some(now), false);
        assert_eq!(result.outdoor, stored(3.0, 0.7, 25.0));
        assert_eq!(result.indoor, stored(2.0, 0.6, 15.0));
    }

    #[test]
    fn leave_indoor_overwrites_indoor_slot_only() {
        let (out, ind, now) = (
            view(1.0, 0.5, 20.0),
            view(2.0, 0.6, 15.0),
            view(3.0, 0.7, 25.0),
        );
        let result = views_on_leave(out, ind, Some(now), true);
        assert_eq!(result.outdoor, stored(1.0, 0.5, 20.0));
        assert_eq!(result.indoor, stored(3.0, 0.7, 25.0));
    }

    #[test]
    fn leave_without_map_keeps_both_slots() {
        let (out, ind) = (view(1.0, 0.5, 20.0), view(2.0, 0.6, 15.0));
        for indoor_now in [false, true] {
            let result = views_on_leave(out, ind, None, indoor_now);
            assert_eq!(result.outdoor, stored(1.0, 0.5, 20.0));
            assert_eq!(result.indoor, stored(2.0, 0.6, 15.0));
        }
    }

    #[test]
    fn each_character_gets_its_own_view() {
        let mut config = Config::default();
        let key_a = character_key("127.0.0.1", 6900, 1);
        let key_b = character_key("127.0.0.1", 6900, 2);
        let saved_a = CharacterCameraViews {
            outdoor: stored(1.0, 0.5, 20.0),
            indoor: stored(2.0, 0.6, 15.0),
        };
        config.character_cameras.insert(key_a.clone(), saved_a);

        assert_eq!(views_for(&config, &key_a), saved_a);
        assert_eq!(views_for(&config, &key_b), CharacterCameraViews::default());
        assert_eq!(views_for(&config, &key_a), saved_a);
    }

    #[test]
    fn first_map_enter_after_load_uses_stored_view() {
        let mut session = SessionState::new();
        let stored_view = view(1.0, 0.5, 20.0);
        session.saved_camera_outdoor = stored_view;
        session.camera_restore_pending = true;

        let first = camera_for_map_enter(&mut session, view(9.0, 0.9, 9.0), false, false);
        assert_view(first, stored_view);
        assert_view(session.saved_camera_outdoor, stored_view);
        assert!(!session.camera_restore_pending);

        let after = view(4.0, 0.4, 14.0);
        let second = camera_for_map_enter(&mut session, after, false, false);
        assert_view(second, after);
        assert_view(session.saved_camera_outdoor, after);
    }

    #[test]
    fn in_session_map_change_keeps_existing_behaviour() {
        let mut session = SessionState::new();
        let outdoor_view = view(1.0, 0.5, 20.0);
        let indoor_view = view(0.0, 0.6, 15.0);

        let entering_indoor = camera_for_map_enter(&mut session, outdoor_view, false, true);
        assert_view(entering_indoor, SavedCameraView::default());
        assert_view(session.saved_camera_outdoor, outdoor_view);

        let back_outdoor = camera_for_map_enter(&mut session, indoor_view, true, false);
        assert_view(back_outdoor, outdoor_view);
        assert_view(session.saved_camera_indoor, indoor_view);
    }
}
