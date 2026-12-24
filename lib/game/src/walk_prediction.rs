use crate::movement::MovementState;
use crate::path::PathNode;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WalkPredictionConfig {
    pub tolerance_cells: f32,
    pub grace_secs: f32,
    pub ack_timeout_secs: f32,
}

impl Default for WalkPredictionConfig {
    fn default() -> Self {
        Self {
            tolerance_cells: 2.0,
            grace_secs: 0.5,
            ack_timeout_secs: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reconcile {
    Keep,
    Redirect {
        dest: (u16, u16),
    },
    Snap {
        cell: (u16, u16),
        then_dest: Option<(u16, u16)>,
    },
}

pub struct WalkPrediction {
    cfg: WalkPredictionConfig,
    shadow: MovementState,
    active: bool,
    pending: Option<((u16, u16), f32)>,
    diverged_since: Option<f32>,
}

impl WalkPrediction {
    pub fn new(cfg: WalkPredictionConfig) -> Self {
        Self {
            cfg,
            shadow: MovementState::new(0, 0),
            active: false,
            pending: None,
            diverged_since: None,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn pending_dest(&self) -> Option<(u16, u16)> {
        self.pending.map(|(dest, _)| dest)
    }

    pub fn shadow_cell(&self) -> (u16, u16) {
        self.shadow.cell_position()
    }

    pub fn shadow_position(&self) -> (f32, f32) {
        self.shadow.position()
    }

    pub fn set_speed(&mut self, speed: u16) {
        todo!()
    }

    pub fn reset(&mut self) {
        todo!()
    }

    pub fn begin(&mut self, cell: (u16, u16), dest: (u16, u16), speed: u16, now: f32) {
        todo!()
    }

    pub fn on_server_move(
        &mut self,
        start: (u16, u16),
        dest: (u16, u16),
        shadow_path: Vec<PathNode>,
        now: f32,
        pred_pos: (f32, f32),
        pred_dest: Option<(u16, u16)>,
    ) -> Reconcile {
        todo!()
    }

    pub fn update(
        &mut self,
        elapsed: f32,
        pred_pos: (f32, f32),
        pred_moving: bool,
        pred_dest: Option<(u16, u16)>,
    ) -> Reconcile {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> WalkPredictionConfig {
        WalkPredictionConfig {
            tolerance_cells: 2.0,
            grace_secs: 0.5,
            ack_timeout_secs: 1.0,
        }
    }

    fn line(from: (u16, u16), to: (u16, u16)) -> Vec<PathNode> {
        let (mut x, mut y) = (from.0 as i32, from.1 as i32);
        let mut path = Vec::new();
        while (x, y) != (to.0 as i32, to.1 as i32) {
            let dx = (to.0 as i32 - x).signum();
            let dy = (to.1 as i32 - y).signum();
            x += dx;
            y += dy;
            path.push(PathNode {
                id: 0,
                parent_id: 0,
                x: x as u16,
                y: y as u16,
                g_cost: 0,
                f_cost: 0,
                is_open: false,
                is_diagonal: dx != 0 && dy != 0,
            });
        }
        path
    }

    fn begun(cell: (u16, u16), dest: (u16, u16), now: f32) -> WalkPrediction {
        let mut p = WalkPrediction::new(cfg());
        p.begin(cell, dest, 150, now);
        p
    }

    fn acked(cell: (u16, u16), dest: (u16, u16), now: f32) -> WalkPrediction {
        let mut p = begun(cell, dest, now);
        let r = p.on_server_move(
            cell,
            dest,
            line(cell, dest),
            now,
            (cell.0 as f32, cell.1 as f32),
            Some(dest),
        );
        assert_eq!(r, Reconcile::Keep);
        p
    }

    #[test]
    fn walk_prediction_begin_activates_with_pending_dest() {
        let mut p = WalkPrediction::new(cfg());
        assert!(!p.is_active());
        p.begin((10, 10), (15, 10), 150, 5.0);
        assert!(p.is_active());
        assert_eq!(p.pending_dest(), Some((15, 10)));
    }

    #[test]
    fn server_ack_other_dest_redirects_without_snap() {
        let mut p = begun((10, 10), (15, 10), 10.0);
        let r = p.on_server_move(
            (10, 10),
            (15, 12),
            line((10, 10), (15, 12)),
            10.1,
            (11.4, 10.0),
            Some((15, 10)),
        );
        assert_eq!(r, Reconcile::Redirect { dest: (15, 12) });
    }

    #[test]
    fn server_start_far_from_prediction_snaps() {
        let mut p = begun((10, 10), (15, 10), 10.0);
        let r = p.on_server_move(
            (10, 10),
            (15, 10),
            line((10, 10), (15, 10)),
            10.1,
            (13.0, 10.0),
            Some((15, 10)),
        );
        assert_eq!(
            r,
            Reconcile::Snap {
                cell: (10, 10),
                then_dest: Some((15, 10))
            }
        );
    }

    #[test]
    fn unacked_walk_kept_before_timeout() {
        let mut p = begun((10, 10), (15, 10), 10.0);
        let r = p.update(10.9, (10.5, 10.0), true, Some((15, 10)));
        assert_eq!(r, Reconcile::Keep);
    }

    #[test]
    fn settled_other_cell_returns_to_shadow() {
        let mut p = acked((10, 10), (15, 10), 10.0);
        assert_eq!(
            p.update(11.0, (14.0, 10.0), false, None),
            Reconcile::Redirect { dest: (15, 10) }
        );
        assert!(p.is_active());
        assert_eq!(
            p.update(11.0, (12.0, 10.0), false, None),
            Reconcile::Snap {
                cell: (15, 10),
                then_dest: None
            }
        );
    }

    #[test]
    fn reset_drops_old_shadow() {
        let mut p = begun((10, 10), (15, 10), 10.0);
        p.reset();
        assert!(!p.is_active());
        p.begin((20, 20), (25, 20), 150, 12.0);
        assert_eq!(p.shadow_cell(), (20, 20));
    }

    #[test]
    fn begin_while_active_keeps_shadow() {
        let mut p = begun((10, 10), (15, 10), 10.0);
        p.begin((12, 10), (18, 10), 150, 10.2);
        assert_eq!(p.shadow_cell(), (10, 10));
        assert_eq!(p.pending_dest(), Some((18, 10)));
    }

    #[test]
    fn set_speed_applies_to_shadow() {
        let mut p = begun((10, 10), (11, 10), 0.0);
        p.set_speed(300);
        p.on_server_move(
            (10, 10),
            (11, 10),
            line((10, 10), (11, 10)),
            0.0,
            (10.0, 10.0),
            Some((11, 10)),
        );
        p.update(0.2, (10.5, 10.0), true, Some((11, 10)));
        assert!(p.shadow_position().0 < 10.9, "{:?}", p.shadow_position());
        p.update(0.31, (11.0, 10.0), false, None);
        assert_eq!(p.shadow_cell(), (11, 10));
    }

    #[test]
    fn server_ack_same_dest_keeps_prediction() {
        let mut p = begun((10, 10), (15, 10), 10.0);
        let r = p.on_server_move(
            (10, 10),
            (15, 10),
            line((10, 10), (15, 10)),
            10.1,
            (11.4, 10.0),
            Some((15, 10)),
        );
        assert_eq!(r, Reconcile::Keep);
        assert_eq!(p.pending_dest(), None);
    }

    #[test]
    fn unacked_walk_rolls_back_after_timeout() {
        let mut p = begun((10, 10), (15, 10), 10.0);
        let r = p.update(11.01, (10.5, 10.0), true, Some((15, 10)));
        assert_eq!(r, Reconcile::Redirect { dest: (10, 10) });
        assert_eq!(p.pending_dest(), None);
    }

    #[test]
    fn divergence_snaps_only_after_grace() {
        let mut p = acked((10, 10), (30, 10), 10.0);
        let far = (20.0, 10.0);
        assert_eq!(p.update(10.0, far, true, Some((30, 10))), Reconcile::Keep);
        assert_eq!(p.update(10.4, far, true, Some((30, 10))), Reconcile::Keep);
        assert_eq!(
            p.update(10.5, far, true, Some((30, 10))),
            Reconcile::Snap {
                cell: (13, 10),
                then_dest: Some((30, 10))
            }
        );
    }

    #[test]
    fn settled_same_cell_deactivates() {
        let mut p = acked((10, 10), (15, 10), 10.0);
        let r = p.update(11.0, (15.0, 10.0), false, None);
        assert_eq!(r, Reconcile::Keep);
        assert!(!p.is_active());
    }
}
