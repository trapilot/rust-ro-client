use ragnarok_formats::gat::GatFile;

pub use movement::path::PathNode;

pub struct MoveAction {
    pub dest_x: u16,
    pub dest_y: u16,
    pub path: Vec<PathNode>,
}

/// Cell reach as the server measures it: circular, minus a bonus that makes a
/// straight line read one cell shorter than it is.
pub fn reach_cell_distance(dx: i32, dy: i32) -> i32 {
    let squared = (dx * dx + dy * dy) as f64;
    (squared.sqrt() - 0.1).max(0.0) as i32
}

pub fn in_attack_range(px: i32, py: i32, target_x: i32, target_y: i32, range: i32) -> bool {
    reach_cell_distance(px - target_x, py - target_y) <= range.max(0)
}

pub fn compute_destination_within_range(
    px: i32,
    py: i32,
    target_x: i32,
    target_y: i32,
    range: i32,
) -> (i32, i32) {
    let dx = px - target_x;
    let dy = py - target_y;

    let length = ((dx * dx + dy * dy) as f64).sqrt();
    if length == 0.0 {
        return (target_x, target_y);
    }

    let dir_x = (dx as f64 / length) * range as f64;
    let dir_y = (dy as f64 / length) * range as f64;

    (
        target_x + dir_x.round() as i32,
        target_y + dir_y.round() as i32,
    )
}

pub fn try_move_to_range(
    gat: &GatFile,
    src_x: u16,
    src_y: u16,
    dest_x: i32,
    dest_y: i32,
    range: i32,
) -> Option<MoveAction> {
    let (dest_x, dest_y) =
        compute_destination_within_range(src_x as i32, src_y as i32, dest_x, dest_y, range);

    if let Some(action) = try_move_to(gat, src_x, src_y, dest_x, dest_y) {
        return Some(action);
    }

    let offsets = [
        (1, 0),
        (1, 1),
        (1, -1),
        (-1, 0),
        (-1, 1),
        (-1, -1),
        (0, 1),
        (0, -1),
    ];
    for (dx, dy) in offsets {
        let nx = dest_x + dx;
        let ny = dest_y + dy;
        if let Some(action) = try_move_to(gat, src_x, src_y, nx, ny) {
            return Some(action);
        }
    }

    None
}

pub const CHASE_WALK_RESEND_SECS: f32 = 0.5;

pub enum ChaseWalk {
    Send(MoveAction),
    Hold,
    Unreachable,
}

/// `moving_dest` is `Some` only while the player is moving.
pub fn plan_chase_walk(
    gat: &GatFile,
    player: (u16, u16),
    moving_dest: Option<(u16, u16)>,
    target: (i32, i32),
    range: i32,
    cooldown_secs: f32,
) -> ChaseWalk {
    let Some(action) = try_move_to_range(gat, player.0, player.1, target.0, target.1, range) else {
        return ChaseWalk::Unreachable;
    };
    let current_dest_still_reaches_target = moving_dest.is_some_and(|(dx, dy)| {
        in_attack_range(dx as i32, dy as i32, target.0, target.1, range)
            || (dx, dy) == (action.dest_x, action.dest_y)
    });
    if current_dest_still_reaches_target || cooldown_secs > 0.0 {
        return ChaseWalk::Hold;
    }
    ChaseWalk::Send(action)
}

pub fn try_move_to(
    gat: &GatFile,
    src_x: u16,
    src_y: u16,
    dest_x: i32,
    dest_y: i32,
) -> Option<MoveAction> {
    if !gat.is_walkable(dest_x, dest_y) {
        return None;
    }
    let path = path_search(gat, src_x, src_y, dest_x as u16, dest_y as u16);
    if path.is_empty() {
        return None;
    }
    Some(MoveAction {
        dest_x: dest_x as u16,
        dest_y: dest_y as u16,
        path,
    })
}

pub fn path_search(
    gat: &GatFile,
    source_x: u16,
    source_y: u16,
    destination_x: u16,
    destination_y: u16,
) -> Vec<PathNode> {
    let cells: Vec<u16> = gat.cells.iter().map(|c| c.cell_flags).collect();
    movement::path::path_search_client_side_algorithm(
        gat.width as u16,
        gat.height as u16,
        &cells,
        source_x,
        source_y,
        destination_x,
        destination_y,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_gat_bytes(width: i32, height: i32, walkable: &[bool]) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(b"GRAT");
        data.push(1);
        data.push(2);
        data.extend_from_slice(&width.to_le_bytes());
        data.extend_from_slice(&height.to_le_bytes());
        for &w in walkable {
            for _ in 0..4 {
                data.extend_from_slice(&0.0_f32.to_le_bytes());
            }
            let cell_type: i32 = if w { 0 } else { 1 };
            data.extend_from_slice(&cell_type.to_le_bytes());
        }
        data
    }

    #[test]
    fn try_move_to_walkable_returns_path() {
        let walkable = vec![true; 9];
        let data = build_gat_bytes(3, 3, &walkable);
        let gat = GatFile::parse(&data).unwrap();
        let action = try_move_to(&gat, 0, 0, 2, 2);
        assert!(action.is_some());
        let action = action.unwrap();
        assert_eq!(action.dest_x, 2);
        assert_eq!(action.dest_y, 2);
        assert!(!action.path.is_empty());
    }

    #[test]
    fn try_move_to_unwalkable_returns_none() {
        let mut walkable = vec![true; 4];
        walkable[3] = false;
        let data = build_gat_bytes(2, 2, &walkable);
        let gat = GatFile::parse(&data).unwrap();
        assert!(try_move_to(&gat, 0, 0, 1, 1).is_none());
        assert!(try_move_to(&gat, 0, 0, 5, 5).is_none());
    }

    #[test]
    fn path_search_navigates_around_blocked_cells() {
        let mut walkable = vec![true; 16];
        walkable[1] = false;
        walkable[5] = false;
        let data = build_gat_bytes(4, 4, &walkable);
        let gat = GatFile::parse(&data).unwrap();

        let path = path_search(&gat, 0, 0, 3, 0);
        assert!(!path.is_empty());
        assert_eq!((path.last().unwrap().x, path.last().unwrap().y), (3, 0));
        for node in &path {
            assert!((node.x, node.y) != (1, 0));
            assert!((node.x, node.y) != (1, 1));
        }
    }

    #[test]
    fn try_move_to_walks_around_long_wall() {
        let (width, height) = (60, 60);
        let mut walkable = vec![true; width * height];
        for y in 10..50 {
            walkable[y * width + 30] = false;
        }
        let data = build_gat_bytes(width as i32, height as i32, &walkable);
        let gat = GatFile::parse(&data).unwrap();

        let action = try_move_to(&gat, 25, 30, 35, 30).expect("a detour exists around the wall");
        let last = action.path.last().unwrap();
        assert_eq!((last.x, last.y), (35, 30));
        assert!(
            action
                .path
                .iter()
                .all(|n| n.x != 30 || !(10..50).contains(&n.y))
        );
    }

    #[test]
    fn path_search_uses_diagonal_steps_on_open_ground() {
        let walkable = vec![true; 36];
        let data = build_gat_bytes(6, 6, &walkable);
        let gat = GatFile::parse(&data).unwrap();

        let path = path_search(&gat, 0, 0, 5, 5);
        assert_eq!((path.last().unwrap().x, path.last().unwrap().y), (5, 5));
        assert!(
            path.iter().any(|n| n.is_diagonal),
            "an open diagonal must be walked diagonally, not as a staircase"
        );
        // The cheapest route is 5 diagonal steps and no orthogonal ones.
        assert_eq!(path.len(), 5);
    }

    #[test]
    fn compute_destination_within_range_north_east() {
        let (dx, dy) = compute_destination_within_range(10, 5, 0, 0, 3);
        assert_eq!((dx, dy), (3, 1));
    }

    #[test]
    fn approach_cell_is_within_reach_on_every_diagonal() {
        for range in 1..=9 {
            let (dx, dy) = compute_destination_within_range(40, 40, 20, 20, range);
            assert!(
                in_attack_range(dx, dy, 20, 20, range),
                "range {range} lands on ({dx},{dy}), out of reach"
            );
        }
    }

    #[test]
    fn reach_is_circular_with_the_straight_line_bonus() {
        assert!(in_attack_range(6, 0, 0, 0, 5));
        assert!(!in_attack_range(7, 0, 0, 0, 5));
        assert!(in_attack_range(3, 3, 0, 0, 5));
        assert!(!in_attack_range(5, 5, 0, 0, 5));
        assert!(in_attack_range(1, 1, 0, 0, 1));
    }

    #[test]
    fn compute_destination_within_range_south_west() {
        let (dx, dy) = compute_destination_within_range(-5, -8, 0, 0, 2);
        assert_eq!((dx, dy), (-1, -2));
    }

    #[test]
    fn compute_destination_within_range_same_position() {
        let (dx, dy) = compute_destination_within_range(5, 5, 5, 5, 3);
        assert_eq!((dx, dy), (5, 5));
    }

    #[test]
    fn compute_destination_within_range_axis_aligned() {
        let (dx, dy) = compute_destination_within_range(0, 10, 0, 0, 3);
        assert_eq!((dx, dy), (0, 3));
    }

    #[test]
    fn try_move_to_range_stops_within_range() {
        let walkable = vec![true; 25];
        let data = build_gat_bytes(5, 5, &walkable);
        let gat = GatFile::parse(&data).unwrap();

        let action = try_move_to_range(&gat, 0, 0, 4, 4, 2);
        assert!(action.is_some());
        let action = action.unwrap();
        assert_eq!(action.dest_x, 3);
        assert_eq!(action.dest_y, 3);
    }

    fn open_gat(width: i32, height: i32) -> GatFile {
        let data = build_gat_bytes(width, height, &vec![true; (width * height) as usize]);
        GatFile::parse(&data).unwrap()
    }

    const FRAME_SECS: f32 = 1.0 / 60.0;
    const ACK_DELAY_FRAMES: u32 = 12;
    const FRAMES_PER_CELL: u32 = 9;

    struct ChaseSim {
        gat: GatFile,
        player: (u16, u16),
        target: (i32, i32),
        range: i32,
        cooldown: f32,
        moving_dest: Option<(u16, u16)>,
        walk: std::collections::VecDeque<(u16, u16)>,
        frames_into_cell: u32,
        pending_ack: Option<(u32, (u16, u16))>,
        send_frames: Vec<u32>,
    }

    impl ChaseSim {
        fn new(player: (u16, u16), target: (i32, i32), range: i32) -> Self {
            Self {
                gat: open_gat(60, 60),
                player,
                target,
                range,
                cooldown: 0.0,
                moving_dest: None,
                walk: Default::default(),
                frames_into_cell: 0,
                pending_ack: None,
                send_frames: vec![],
            }
        }

        fn in_range(&self) -> bool {
            in_attack_range(
                self.player.0 as i32,
                self.player.1 as i32,
                self.target.0,
                self.target.1,
                self.range,
            )
        }

        fn run(&mut self, frames: u32, mut move_target: impl FnMut(u32, &mut (i32, i32))) {
            for frame in 0..frames {
                self.cooldown = (self.cooldown - FRAME_SECS).max(0.0);
                if let Some((ack_frame, dest)) = self.pending_ack {
                    if frame >= ack_frame {
                        self.pending_ack = None;
                        self.moving_dest = Some(dest);
                        self.frames_into_cell = 0;
                        self.walk = try_move_to(
                            &self.gat,
                            self.player.0,
                            self.player.1,
                            dest.0 as i32,
                            dest.1 as i32,
                        )
                        .map(|action| action.path.iter().map(|n| (n.x, n.y)).collect())
                        .unwrap_or_default();
                    }
                }
                if let Some(next) = self.walk.front().copied() {
                    self.frames_into_cell += 1;
                    if self.frames_into_cell >= FRAMES_PER_CELL {
                        self.frames_into_cell = 0;
                        self.player = next;
                        self.walk.pop_front();
                        if self.walk.is_empty() {
                            self.moving_dest = None;
                        }
                    }
                }
                move_target(frame, &mut self.target);
                if self.in_range() {
                    return;
                }
                let plan = plan_chase_walk(
                    &self.gat,
                    self.player,
                    self.moving_dest,
                    self.target,
                    self.range,
                    self.cooldown,
                );
                if let ChaseWalk::Send(action) = plan {
                    self.send_frames.push(frame);
                    self.cooldown = CHASE_WALK_RESEND_SECS;
                    self.pending_ack =
                        Some((frame + ACK_DELAY_FRAMES, (action.dest_x, action.dest_y)));
                }
            }
        }
    }

    #[test]
    fn chase_plan_sends_walk_when_standing() {
        let gat = open_gat(60, 60);
        match plan_chase_walk(&gat, (5, 20), None, (30, 20), 1, 0.0) {
            ChaseWalk::Send(action) => assert!(in_attack_range(
                action.dest_x as i32,
                action.dest_y as i32,
                30,
                20,
                1
            )),
            _ => panic!("a standing player out of range must start a walk"),
        }
    }

    #[test]
    fn chase_plan_holds_while_current_dest_reaches_target() {
        let gat = open_gat(60, 60);
        let recomputed = try_move_to_range(&gat, 10, 35, 30, 20, 1).unwrap();
        assert_ne!(
            (recomputed.dest_x, recomputed.dest_y),
            (29, 20),
            "the rounding must flip"
        );
        let plan = plan_chase_walk(&gat, (10, 35), Some((29, 20)), (30, 20), 1, 0.0);
        assert!(matches!(plan, ChaseWalk::Hold));
    }

    #[test]
    fn chase_plan_repaths_when_target_leaves_dest_reach() {
        let gat = open_gat(60, 60);
        match plan_chase_walk(&gat, (10, 20), Some((29, 20)), (35, 20), 1, 0.0) {
            ChaseWalk::Send(action) => assert_eq!((action.dest_x, action.dest_y), (34, 20)),
            _ => panic!("a destination out of reach of the target must be replaced"),
        }
    }

    #[test]
    fn chase_plan_repath_waits_for_cooldown() {
        let gat = open_gat(60, 60);
        let plan = plan_chase_walk(&gat, (10, 20), Some((29, 20)), (35, 20), 1, 0.2);
        assert!(matches!(plan, ChaseWalk::Hold));
    }

    #[test]
    fn chase_plan_standing_waits_for_cooldown() {
        let gat = open_gat(60, 60);
        let plan = plan_chase_walk(&gat, (5, 20), None, (30, 20), 1, 0.2);
        assert!(matches!(plan, ChaseWalk::Hold));
    }

    #[test]
    fn chase_plan_unreachable_target() {
        let (width, height) = (15, 15);
        let mut walkable = vec![true; width * height];
        for y in 5..10 {
            for x in 5..10 {
                walkable[y * width + x] = false;
            }
        }
        let gat = GatFile::parse(&build_gat_bytes(width as i32, height as i32, &walkable)).unwrap();
        for cooldown in [0.0, 0.3] {
            let plan = plan_chase_walk(&gat, (0, 0), None, (7, 7), 1, cooldown);
            assert!(
                matches!(plan, ChaseWalk::Unreachable),
                "cooldown {cooldown}"
            );
        }
    }

    #[test]
    fn chase_walk_stationary_target_sends_one_request() {
        let mut sim = ChaseSim::new((5, 20), (30, 20), 1);
        sim.run(2000, |_, _| {});
        assert!(sim.in_range(), "the player must arrive");
        assert_eq!(
            sim.send_frames.len(),
            1,
            "sent at frames {:?}",
            sim.send_frames
        );
    }

    #[test]
    fn chase_walk_moving_target_repaths_at_most_every_resend_interval() {
        let mut sim = ChaseSim::new((5, 20), (30, 20), 1);
        sim.run(180, |frame, target| {
            if frame % 30 == 29 {
                target.0 += 1;
            }
        });
        let min_gap_frames = (CHASE_WALK_RESEND_SECS / FRAME_SECS) as u32;
        for pair in sim.send_frames.windows(2) {
            assert!(
                pair[1] - pair[0] >= min_gap_frames,
                "sent at frames {:?}",
                sim.send_frames
            );
        }
        assert!(
            sim.send_frames.len() >= 2,
            "sent at frames {:?}",
            sim.send_frames
        );
    }
}
