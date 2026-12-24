use crate::movement::MovementState;
use crate::path::PathNode;
use std::collections::VecDeque;

const MAX_PENDING: usize = 8;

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
    pending: VecDeque<((u16, u16), f32)>,
    diverged_since: Option<f32>,
}

impl WalkPrediction {
    pub fn new(cfg: WalkPredictionConfig) -> Self {
        Self {
            cfg,
            shadow: MovementState::new(0, 0),
            active: false,
            pending: VecDeque::new(),
            diverged_since: None,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn pending_dest(&self) -> Option<(u16, u16)> {
        self.pending.back().map(|&(dest, _)| dest)
    }

    pub fn shadow_cell(&self) -> (u16, u16) {
        self.shadow.cell_position()
    }

    pub fn shadow_position(&self) -> (f32, f32) {
        self.shadow.position()
    }

    pub fn set_speed(&mut self, speed: u16) {
        self.shadow.set_speed(speed);
    }

    pub fn reset(&mut self) {
        self.active = false;
        self.pending.clear();
        self.diverged_since = None;
    }

    pub fn begin(&mut self, cell: (u16, u16), dest: (u16, u16), speed: u16, now: f32) {
        if !self.active {
            self.shadow = MovementState::new(cell.0, cell.1);
            self.shadow.set_speed(speed);
            self.active = true;
        }
        if self.pending.len() == MAX_PENDING {
            self.pending.pop_front();
        }
        self.pending.push_back((dest, now));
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
        self.shadow.set_position(start.0 as f32, start.1 as f32);
        self.shadow.start_move(shadow_path, now);
        let acked = self
            .pending
            .iter()
            .position(|&(pending, _)| pending == dest)
            .map_or(1, |index| index + 1);
        self.pending.drain(..acked.min(self.pending.len()));
        let far = chebyshev(pred_pos, cell_center(start)) > self.cfg.tolerance_cells;
        match (self.pending.back(), far) {
            (Some(&(newest, _)), true) => Reconcile::Snap {
                cell: start,
                then_dest: Some(newest),
            },
            (Some(_), false) => Reconcile::Keep,
            (None, true) => Reconcile::Snap {
                cell: start,
                then_dest: Some(dest),
            },
            (None, false) if pred_dest != Some(dest) => Reconcile::Redirect { dest },
            (None, false) => Reconcile::Keep,
        }
    }

    pub fn update(&mut self, elapsed: f32, pred_pos: (f32, f32), pred_moving: bool) -> Reconcile {
        self.shadow.update(elapsed);
        if self
            .pending
            .front()
            .is_some_and(|&(_, sent_at)| elapsed - sent_at > self.cfg.ack_timeout_secs)
        {
            self.pending.clear();
            return self.back_to_shadow(pred_pos);
        }
        if chebyshev(pred_pos, self.shadow.position()) > self.cfg.tolerance_cells {
            let since = *self.diverged_since.get_or_insert(elapsed);
            if elapsed - since >= self.cfg.grace_secs {
                self.diverged_since = None;
                return Reconcile::Snap {
                    cell: self.shadow.cell_position(),
                    then_dest: self
                        .shadow
                        .is_moving()
                        .then(|| self.shadow.destination())
                        .flatten(),
                };
            }
        } else {
            self.diverged_since = None;
        }
        if self.pending.is_empty() && !pred_moving && !self.shadow.is_moving() {
            if self.shadow.cell_position() == cell_of(pred_pos) {
                self.active = false;
                return Reconcile::Keep;
            }
            return self.back_to_shadow(pred_pos);
        }
        Reconcile::Keep
    }

    fn back_to_shadow(&self, pred_pos: (f32, f32)) -> Reconcile {
        let dest = self.shadow_dest();
        if chebyshev(pred_pos, cell_center(dest)) <= self.cfg.tolerance_cells {
            Reconcile::Redirect { dest }
        } else {
            Reconcile::Snap {
                cell: self.shadow.cell_position(),
                then_dest: self
                    .shadow
                    .is_moving()
                    .then(|| self.shadow.destination())
                    .flatten(),
            }
        }
    }

    fn shadow_dest(&self) -> (u16, u16) {
        self.shadow
            .is_moving()
            .then(|| self.shadow.destination())
            .flatten()
            .unwrap_or_else(|| self.shadow.cell_position())
    }
}

fn chebyshev(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

fn cell_of(pos: (f32, f32)) -> (u16, u16) {
    (pos.0.round() as u16, pos.1.round() as u16)
}

fn cell_center(cell: (u16, u16)) -> (f32, f32) {
    (cell.0 as f32, cell.1 as f32)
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
        let r = p.update(10.9, (10.5, 10.0), true);
        assert_eq!(r, Reconcile::Keep);
    }

    #[test]
    fn settled_other_cell_returns_to_shadow() {
        let mut p = acked((10, 10), (15, 10), 10.0);
        assert_eq!(
            p.update(11.0, (14.0, 10.0), false),
            Reconcile::Redirect { dest: (15, 10) }
        );
        assert!(p.is_active());
        assert_eq!(
            p.update(11.0, (12.0, 10.0), false),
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
        p.update(0.2, (10.5, 10.0), true);
        assert!(p.shadow_position().0 < 10.9, "{:?}", p.shadow_position());
        p.update(0.31, (11.0, 10.0), false);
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
        let r = p.update(11.01, (10.5, 10.0), true);
        assert_eq!(r, Reconcile::Redirect { dest: (10, 10) });
        assert_eq!(p.pending_dest(), None);
    }

    #[test]
    fn divergence_snaps_only_after_grace() {
        let mut p = acked((10, 10), (30, 10), 10.0);
        let far = (20.0, 10.0);
        assert_eq!(p.update(10.0, far, true), Reconcile::Keep);
        assert_eq!(p.update(10.4, far, true), Reconcile::Keep);
        assert_eq!(
            p.update(10.5, far, true),
            Reconcile::Snap {
                cell: (13, 10),
                then_dest: Some((30, 10))
            }
        );
    }

    #[test]
    fn settled_same_cell_deactivates() {
        let mut p = acked((10, 10), (15, 10), 10.0);
        let r = p.update(11.0, (15.0, 10.0), false);
        assert_eq!(r, Reconcile::Keep);
        assert!(!p.is_active());
    }

    #[test]
    fn stale_ack_does_not_redirect_to_older_dest() {
        let a = (15, 10);
        let b = (10, 14);
        let mut p = WalkPrediction::new(cfg());
        p.begin((10, 10), a, 150, 10.0);
        p.begin((10, 10), b, 150, 10.2);

        let r = p.on_server_move((10, 10), a, line((10, 10), a), 10.3, (10.0, 10.5), Some(b));
        assert_eq!(r, Reconcile::Keep);
        assert_eq!(p.pending_dest(), Some(b));

        let r = p.on_server_move((10, 11), b, line((10, 11), b), 10.5, (10.0, 11.5), Some(b));
        assert_eq!(r, Reconcile::Keep);
        assert_eq!(p.pending_dest(), None);
    }

    #[test]
    fn later_ack_drops_unacked_older_request() {
        let a = (15, 10);
        let b = (10, 14);
        let mut p = WalkPrediction::new(cfg());
        p.begin((10, 10), a, 150, 10.0);
        p.begin((10, 10), b, 150, 10.2);

        let r = p.on_server_move((10, 10), b, line((10, 10), b), 10.3, (10.0, 10.5), Some(b));
        assert_eq!(r, Reconcile::Keep);
        assert_eq!(p.pending_dest(), None);
        assert_eq!(p.update(11.5, (10.0, 12.0), true), Reconcile::Keep);
    }

    #[test]
    fn server_changed_dest_for_latest_request_redirects() {
        let a = (15, 10);
        let a2 = (15, 12);
        let mut p = WalkPrediction::new(cfg());
        p.begin((10, 10), a, 150, 10.0);

        let r = p.on_server_move(
            (10, 10),
            a2,
            line((10, 10), a2),
            10.1,
            (11.0, 10.0),
            Some(a),
        );
        assert_eq!(r, Reconcile::Redirect { dest: a2 });
        assert_eq!(p.pending_dest(), None);
    }

    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }
    }

    struct Harness {
        pred: MovementState,
        wp: WalkPrediction,
        now: f32,
    }

    impl Harness {
        fn apply(&mut self, r: Reconcile) {
            match r {
                Reconcile::Keep => {}
                Reconcile::Redirect { dest } => {
                    let path = line(self.pred.cell_position(), dest);
                    if path.is_empty() {
                        self.pred.correct_to_cell(dest.0 as f32, dest.1 as f32);
                    } else {
                        self.pred.start_move(path, self.now);
                    }
                }
                Reconcile::Snap { cell, then_dest } => {
                    self.pred.correct_to_cell(cell.0 as f32, cell.1 as f32);
                    if let Some(dest) = then_dest {
                        let path = line(cell, dest);
                        if !path.is_empty() {
                            self.pred.start_move(path, self.now);
                        }
                    }
                }
            }
        }

        fn pred_dest(&self) -> Option<(u16, u16)> {
            self.pred
                .is_moving()
                .then(|| self.pred.destination())
                .flatten()
        }

        fn frame(&mut self, dt: f32) {
            self.now += dt;
            self.pred.update(self.now);
            self.pred.decay_correction(dt);
            if self.wp.is_active() {
                let r = self
                    .wp
                    .update(self.now, self.pred.position(), self.pred.is_moving());
                self.apply(r);
            }
        }

        fn run(&mut self, secs: f32) {
            let mut left = secs;
            while left > 0.0 {
                let dt = left.min(1.0 / 60.0);
                self.frame(dt);
                left -= dt;
            }
        }

        fn click(&mut self, dest: (u16, u16)) -> bool {
            let src = self.pred.cell_position();
            let path = line(src, dest);
            if path.is_empty() {
                return false;
            }
            self.wp.begin(src, dest, 150, self.now);
            self.pred.start_move(path, self.now);
            true
        }

        fn ack(&mut self, start: (u16, u16), dest: (u16, u16)) {
            let path = line(start, dest);
            if path.is_empty() || !self.wp.is_active() {
                return;
            }
            let pred_dest = self.pred_dest();
            let r = self.wp.on_server_move(
                start,
                dest,
                path,
                self.now,
                self.pred.position(),
                pred_dest,
            );
            self.apply(r);
        }
    }

    #[test]
    fn random_sequences_always_converge_to_shadow() {
        let cfg = cfg();
        for seed in 1..=1000u64 {
            let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            let mut h = Harness {
                pred: MovementState::new(6, 6),
                wp: WalkPrediction::new(cfg),
                now: 100.0,
            };
            let mut sent: Vec<(u16, u16)> = Vec::new();
            for _ in 0..20 {
                h.run(rng.below(40) as f32 / 100.0);
                match rng.below(3) {
                    0 => {
                        let dest = (rng.below(13) as u16, rng.below(13) as u16);
                        if h.click(dest) {
                            sent.push(dest);
                        }
                    }
                    1 => {
                        if let Some(dest) = (!sent.is_empty()).then(|| sent.remove(0))
                            && rng.below(10) < 7
                        {
                            let (cx, cy) = h.pred.cell_position();
                            let jitter = |v: u16, r: &mut Rng| {
                                (v as i64 + r.below(5) as i64 - 2).clamp(0, 12) as u16
                            };
                            let start = (jitter(cx, &mut rng), jitter(cy, &mut rng));
                            h.ack(start, dest);
                        }
                    }
                    _ => {}
                }
            }
            h.run(cfg.ack_timeout_secs + cfg.grace_secs + 2.0);
            assert!(!h.wp.is_active(), "seed {seed}: still active");
            assert!(
                !h.pred.is_moving(),
                "seed {seed}: predicted body still moving"
            );
            assert_eq!(
                h.pred.cell_position(),
                h.wp.shadow_cell(),
                "seed {seed}: predicted body ended off the shadow cell"
            );
        }
    }
}
