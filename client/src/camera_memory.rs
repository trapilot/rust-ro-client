use serde::{Deserialize, Serialize};

use crate::App;
use crate::game_state::SessionState;
use ragnarok_game::app_state::AppState;
use ragnarok_game::event::WireCameraViews;
use ragnarok_network::build_camera_view_save_packet;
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

pub const CAMERA_SYNC_DEBOUNCE_MS: u64 = 1000;

const CENTI_PER_UNIT: f32 = 100.0;

fn angle_to_wire(radians: f32) -> i32 {
    (radians.to_degrees() * CENTI_PER_UNIT).round() as i32
}

fn angle_from_wire(centi_degrees: i32) -> f32 {
    (centi_degrees as f32 / CENTI_PER_UNIT).to_radians()
}

fn distance_to_wire(distance: f32) -> i32 {
    (distance * CENTI_PER_UNIT).round() as i32
}

fn distance_from_wire(centi_units: i32) -> f32 {
    centi_units as f32 / CENTI_PER_UNIT
}

pub fn to_wire(views: &CharacterCameraViews) -> WireCameraViews {
    let outdoor = views.outdoor.to_saved();
    let indoor = views.indoor.to_saved();
    WireCameraViews {
        outdoor_yaw: angle_to_wire(outdoor.yaw),
        outdoor_pitch: angle_to_wire(outdoor.pitch),
        outdoor_distance: distance_to_wire(outdoor.distance),
        indoor_yaw: angle_to_wire(indoor.yaw),
        indoor_pitch: angle_to_wire(indoor.pitch),
        indoor_distance: distance_to_wire(indoor.distance),
    }
}

pub fn from_wire(wire: &WireCameraViews) -> CharacterCameraViews {
    CharacterCameraViews {
        outdoor: StoredCameraView {
            yaw: angle_from_wire(wire.outdoor_yaw),
            pitch: angle_from_wire(wire.outdoor_pitch),
            distance: distance_from_wire(wire.outdoor_distance),
        },
        indoor: StoredCameraView {
            yaw: angle_from_wire(wire.indoor_yaw),
            pitch: angle_from_wire(wire.indoor_pitch),
            distance: distance_from_wire(wire.indoor_distance),
        },
    }
}

#[derive(Default)]
pub struct CameraSyncTracker {
    last_sent: Option<WireCameraViews>,
    candidate: Option<(WireCameraViews, u64)>,
}

impl CameraSyncTracker {
    pub fn observe(&mut self, current: WireCameraViews, now_ms: u64) -> Option<WireCameraViews> {
        if self.last_sent == Some(current) {
            self.candidate = None;
            return None;
        }
        match self.candidate {
            Some((candidate, since)) if candidate == current => {
                if now_ms.saturating_sub(since) >= CAMERA_SYNC_DEBOUNCE_MS {
                    self.last_sent = Some(current);
                    self.candidate = None;
                    Some(current)
                } else {
                    None
                }
            }
            _ => {
                self.candidate = Some((current, now_ms));
                None
            }
        }
    }

    pub fn flush(&mut self, current: WireCameraViews) -> Option<WireCameraViews> {
        self.candidate = None;
        if self.last_sent == Some(current) {
            return None;
        }
        self.last_sent = Some(current);
        Some(current)
    }

    pub fn mark_received(&mut self, received: WireCameraViews) {
        self.last_sent = Some(received);
        self.candidate = None;
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

pub fn apply_received_view(
    session: &mut SessionState,
    received: &WireCameraViews,
    on_map: bool,
) -> Option<SavedCameraView> {
    let views = from_wire(received);
    session.saved_camera_outdoor = views.outdoor.to_saved();
    session.saved_camera_indoor = views.indoor.to_saved();
    session.camera_sync.mark_received(*received);
    session.camera_restore_pending = !on_map;
    let current = if session.camera_locked {
        session.saved_camera_indoor
    } else {
        session.saved_camera_outdoor
    };
    on_map.then_some(current)
}

pub fn reset_character_camera(session: &mut SessionState) {
    session.saved_camera_outdoor = SavedCameraView::default();
    session.saved_camera_indoor = SavedCameraView::default();
    session.camera_restore_pending = true;
    session.camera_sync.reset();
}

impl App {
    fn current_camera_wire(&self) -> Option<WireCameraViews> {
        let session = &self.game.session;
        if session.app_state != AppState::InGame {
            return None;
        }
        let renderer = session.current_map.as_ref().and(self.renderer.as_ref())?;
        let views = views_on_leave(
            session.saved_camera_outdoor,
            session.saved_camera_indoor,
            Some(renderer.camera.saved_view()),
            session.camera_locked,
        );
        Some(to_wire(&views))
    }

    fn send_camera_view(&self, views: WireCameraViews) {
        self.channel
            .send_packet(build_camera_view_save_packet(&views, self.active_packetver));
    }

    pub(crate) fn sync_camera_view(&mut self) {
        let Some(current) = self.current_camera_wire() else {
            return;
        };
        let now_ms = self.start_time.elapsed().as_millis() as u64;
        if let Some(views) = self.game.session.camera_sync.observe(current, now_ms) {
            self.send_camera_view(views);
        }
    }

    pub(crate) fn flush_camera_view(&mut self) {
        let Some(current) = self.current_camera_wire() else {
            return;
        };
        if let Some(views) = self.game.session.camera_sync.flush(current) {
            self.send_camera_view(views);
        }
    }

    pub(crate) fn receive_camera_view(&mut self, received: WireCameraViews) {
        let on_map = self.game.session.current_map.is_some() && self.renderer.is_some();
        let snap = apply_received_view(&mut self.game.session, &received, on_map);
        if let (Some(saved), Some(renderer)) = (snap, self.renderer.as_mut()) {
            renderer
                .camera
                .on_map_enter(self.game.session.camera_locked, saved);
        }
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

    fn wire(seed: i32) -> WireCameraViews {
        WireCameraViews {
            outdoor_yaw: seed,
            outdoor_pitch: seed + 1,
            outdoor_distance: seed + 2,
            indoor_yaw: seed + 3,
            indoor_pitch: seed + 4,
            indoor_distance: seed + 5,
        }
    }

    fn near(actual: f32, expected: f32, tolerance: f32) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "{actual} vs {expected}"
        );
    }

    #[test]
    fn wire_round_trip_within_precision() {
        let original = CharacterCameraViews {
            outdoor: stored(1.2, -0.6, 345.67),
            indoor: stored(-2.9, 0.4, 12.5),
        };
        let back = from_wire(&to_wire(&original));
        near(back.outdoor.yaw, 1.2, 0.0002);
        near(back.outdoor.pitch, -0.6, 0.0002);
        near(back.outdoor.distance, 345.67, 0.005);
        near(back.indoor.yaw, -2.9, 0.0002);
        near(back.indoor.pitch, 0.4, 0.0002);
        near(back.indoor.distance, 12.5, 0.005);
    }

    #[test]
    fn wire_sanitizes_non_finite() {
        let broken = CharacterCameraViews {
            outdoor: StoredCameraView {
                yaw: f32::NAN,
                pitch: f32::INFINITY,
                distance: f32::NEG_INFINITY,
            },
            indoor: StoredCameraView::default(),
        };
        let defaults = CharacterCameraViews::default();
        assert_eq!(to_wire(&broken), to_wire(&defaults));
    }

    #[test]
    fn wire_saturates_huge_values() {
        let huge = CharacterCameraViews {
            outdoor: stored(0.0, 0.0, 1e12),
            indoor: StoredCameraView::default(),
        };
        assert_eq!(to_wire(&huge).outdoor_distance, i32::MAX);
    }

    #[test]
    fn sync_sends_after_debounce() {
        let mut tracker = CameraSyncTracker::default();
        let view = wire(10);
        assert_eq!(tracker.observe(view, 0), None);
        assert_eq!(tracker.observe(view, CAMERA_SYNC_DEBOUNCE_MS - 1), None);
        assert_eq!(tracker.observe(view, CAMERA_SYNC_DEBOUNCE_MS), Some(view));
    }

    #[test]
    fn sync_restarts_debounce_on_change() {
        let mut tracker = CameraSyncTracker::default();
        let (first, second) = (wire(10), wire(20));
        assert_eq!(tracker.observe(first, 0), None);
        assert_eq!(tracker.observe(second, 500), None);
        assert_eq!(tracker.observe(second, 1400), None);
        assert_eq!(tracker.observe(second, 1500), Some(second));
    }

    #[test]
    fn sync_does_not_resend_same_view() {
        let mut tracker = CameraSyncTracker::default();
        let view = wire(10);
        tracker.observe(view, 0);
        assert_eq!(tracker.observe(view, 1000), Some(view));
        assert_eq!(tracker.observe(view, 2000), None);
        assert_eq!(tracker.observe(view, 9000), None);
    }

    #[test]
    fn flush_sends_pending_once() {
        let mut tracker = CameraSyncTracker::default();
        let view = wire(10);
        tracker.observe(view, 0);
        assert_eq!(tracker.flush(view), Some(view));
        assert_eq!(tracker.flush(view), None);
        assert_eq!(tracker.observe(view, 5000), None);
    }

    #[test]
    fn received_view_is_not_echoed() {
        let mut tracker = CameraSyncTracker::default();
        let view = wire(10);
        tracker.mark_received(view);
        assert_eq!(tracker.observe(view, 0), None);
        assert_eq!(tracker.observe(view, 5000), None);
        assert_eq!(tracker.flush(view), None);
    }

    #[test]
    fn reset_forgets_last_sent() {
        let mut tracker = CameraSyncTracker::default();
        let view = wire(10);
        tracker.mark_received(view);
        tracker.reset();
        tracker.observe(view, 0);
        assert_eq!(tracker.observe(view, 1000), Some(view));
    }

    #[test]
    fn received_before_map_waits_for_map_enter() {
        let mut session = SessionState::new();
        let received = to_wire(&CharacterCameraViews {
            outdoor: stored(1.0, 0.5, 20.0),
            indoor: stored(2.0, 0.6, 15.0),
        });
        assert!(apply_received_view(&mut session, &received, false).is_none());
        assert!(session.camera_restore_pending);
        near(session.saved_camera_outdoor.yaw, 1.0, 0.0002);
        near(session.saved_camera_indoor.distance, 15.0, 0.005);

        let first = camera_for_map_enter(&mut session, view(9.0, 0.9, 9.0), false, false);
        near(first.distance, 20.0, 0.005);
        assert!(!session.camera_restore_pending);
    }

    #[test]
    fn received_on_map_snaps_current_environment() {
        let received = to_wire(&CharacterCameraViews {
            outdoor: stored(1.0, 0.5, 20.0),
            indoor: stored(2.0, 0.6, 15.0),
        });
        for (indoor, expected_distance) in [(false, 20.0), (true, 15.0)] {
            let mut session = SessionState::new();
            session.camera_locked = indoor;
            session.camera_restore_pending = true;
            let snap = apply_received_view(&mut session, &received, true)
                .expect("a view to apply on a live map");
            near(snap.distance, expected_distance, 0.005);
            assert!(!session.camera_restore_pending);
        }
    }

    #[test]
    fn character_switch_resets_to_default() {
        let mut session = SessionState::new();
        session.saved_camera_outdoor = view(1.0, 0.5, 20.0);
        session.saved_camera_indoor = view(2.0, 0.6, 15.0);
        session.camera_sync.mark_received(wire(10));

        reset_character_camera(&mut session);

        assert_view(session.saved_camera_outdoor, SavedCameraView::default());
        assert_view(session.saved_camera_indoor, SavedCameraView::default());
        assert!(session.camera_restore_pending);
        session.camera_sync.observe(wire(10), 0);
        assert_eq!(session.camera_sync.observe(wire(10), 1000), Some(wire(10)));
    }
}
