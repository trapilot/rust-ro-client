use crate::game::quest_window::quest_title;
use crate::helper::wuxia_hud::{self, TEXT, TEXT_GOLD};
use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::data_table::DataTable;
use ragnarok_game::event::GameEvent;
use ragnarok_game::quest::{QuestLog, QuestObjective};
use ragnarok_ui::draw::{self, DrawCall, TextureRef};
use ragnarok_ui::frame::{UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub const QUEST_TRACKER_WINDOW_ID: WidgetId = WidgetId(6300);
const HEADER_ID: WidgetId = WidgetId(6301);

const PANEL_W: f32 = 200.0;
const PANEL_Y: f32 = 156.0;
/// Room left at the right screen edge for the HUD menu column.
const RIGHT_MARGIN: f32 = 48.0;
const HEADER_H: f32 = 20.0;
const LINE_H: f32 = 16.0;
const BOTTOM_PAD: f32 = 2.0;
const TEXT_PAD: f32 = 6.0;
const OBJECTIVE_INDENT: f32 = 10.0;
const MAX_QUESTS: usize = 3;
const MAX_OBJECTIVES: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackerLine {
    Title(String),
    Objective(String),
}

/// The rows under the tracker header: the first active quests of the log, each
/// followed by its first hunt objectives.
pub fn tracker_lines(log: &QuestLog, data: &DataTable) -> Vec<TrackerLine> {
    let mut lines = Vec::new();
    for quest in log.quests.iter().filter(|q| q.active).take(MAX_QUESTS) {
        lines.push(TrackerLine::Title(quest_title(data, quest.id)));
        lines.extend(
            quest
                .objectives
                .iter()
                .take(MAX_OBJECTIVES)
                .map(|o| TrackerLine::Objective(objective_text(o))),
        );
    }
    lines
}

/// The required total is 0 until the server's first hunt update.
fn objective_text(objective: &QuestObjective) -> String {
    let QuestObjective {
        name,
        current,
        required,
        ..
    } = objective;
    if *required == 0 {
        format!("{name} {current}")
    } else {
        format!("{name} {current}/{required}")
    }
}

/// Baseline that centers a line of text in a row starting at `row_y`.
fn baseline(ui: &UiFrame, row_y: f32, row_h: f32) -> f32 {
    (row_y + (row_h - ui.atlas.line_height) * 0.5 + ui.atlas.ascent).round()
}

/// Text cut at `right`, so a long title stays inside the panel.
fn clipped_text(ui: &mut UiFrame, x: f32, y: f32, right: f32, text: &str, color: [f32; 4]) {
    let (vertices, indices) = draw::text_vertices_clipped(text, x, y, color, ui.atlas, x, right);
    if !vertices.is_empty() {
        ui.draw_calls.push(DrawCall {
            vertices,
            indices,
            texture: TextureRef::FontAtlas,
        });
    }
}

/// Quest tracker anchored under the minimap.
#[derive(Default)]
pub struct QuestTrackerWindow {
    has_grf_textures: bool,
    collapsed: bool,
}

impl QuestTrackerWindow {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Window for QuestTrackerWindow {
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

impl InGameWindow for QuestTrackerWindow {
    fn build(&mut self, ui: &mut UiFrame, ctx: &mut BuildCtx) -> Vec<GameEvent> {
        let lines = tracker_lines(ctx.quest_log, ctx.data);
        if lines.is_empty() {
            return Vec::new();
        }
        let shown: &[TrackerLine] = if self.collapsed { &[] } else { &lines };

        let x = (ui.ctx.screen_width - RIGHT_MARGIN - PANEL_W).max(0.0);
        let height = HEADER_H + BOTTOM_PAD + LINE_H * shown.len() as f32;
        let panel = Rect::new(x, PANEL_Y, PANEL_W, height);
        ui.window_fixed(QUEST_TRACKER_WINDOW_ID, panel.w, panel.h, panel.x, panel.y);
        ui.interact(QUEST_TRACKER_WINDOW_ID, panel);

        let header = Rect::new(panel.x, panel.y, panel.w, HEADER_H);
        let toggle = ui.interact(HEADER_ID, header);
        if toggle.hovered() {
            ui.any_interactive_hovered = true;
        }

        wuxia_hud::draw_panel(ui, panel);
        let left = panel.x + TEXT_PAD;
        let right = panel.x + panel.w - TEXT_PAD;
        let header_y = baseline(ui, header.y, header.h);
        ui.text(left, header_y, "Quests", TEXT_GOLD);
        let marker = if self.collapsed { "+" } else { "-" };
        ui.text_right(right, header_y, marker, TEXT_GOLD);

        for (i, line) in shown.iter().enumerate() {
            let y = baseline(ui, header.y + header.h + LINE_H * i as f32, LINE_H);
            match line {
                TrackerLine::Title(text) => clipped_text(ui, left, y, right, text, TEXT_GOLD),
                TrackerLine::Objective(text) => {
                    clipped_text(ui, left + OBJECTIVE_INDENT, y, right, text, TEXT)
                }
            }
        }

        // Applied after drawing: the next frame shows the new state.
        if toggle.clicked() {
            self.collapsed = !self.collapsed;
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ragnarok_game::character::Character;
    use ragnarok_game::data_table::quest_display_table::QuestDisplayTable;
    use ragnarok_game::quest::{Quest, QuestObjective};
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    /// On an 800x600 screen the panel starts at (552, 156) and is 200 wide.
    const IN_HEADER: (f32, f32) = (600.0, 165.0);
    /// Inside the rows of a one-quest, two-objective panel (height 70).
    const IN_BODY: (f32, f32) = (600.0, 200.0);
    const BELOW_PANEL: (f32, f32) = (600.0, 228.0);

    fn objective(name: &str, current: i16, required: i16) -> QuestObjective {
        QuestObjective {
            mob_id: 1002,
            name: name.to_string(),
            current,
            required,
        }
    }

    fn quest(id: u32, active: bool, objectives: Vec<QuestObjective>) -> Quest {
        Quest {
            id,
            active,
            end_time: None,
            objectives,
        }
    }

    fn log(quests: Vec<Quest>) -> QuestLog {
        QuestLog { quests }
    }

    fn one_hunt() -> QuestLog {
        log(vec![quest(
            7,
            true,
            vec![objective("Poring", 3, 10), objective("Drops", 1, 0)],
        )])
    }

    fn title(text: &str) -> TrackerLine {
        TrackerLine::Title(text.to_string())
    }

    fn row(text: &str) -> TrackerLine {
        TrackerLine::Objective(text.to_string())
    }

    #[test]
    fn lists_the_first_three_active_quests_in_log_order() {
        let log = log(vec![
            quest(1, true, Vec::new()),
            quest(2, false, Vec::new()),
            quest(3, true, Vec::new()),
            quest(4, true, Vec::new()),
            quest(5, true, Vec::new()),
        ]);
        assert_eq!(
            tracker_lines(&log, &DataTable::new()),
            [title("Quest 1"), title("Quest 3"), title("Quest 4")]
        );
    }

    #[test]
    fn shows_two_objectives_and_leaves_out_an_unknown_total() {
        let log = log(vec![quest(
            7,
            true,
            vec![
                objective("Poring", 3, 10),
                objective("Drops", 1, 0),
                objective("Lunatic", 0, 5),
            ],
        )]);
        assert_eq!(
            tracker_lines(&log, &DataTable::new()),
            [title("Quest 7"), row("Poring 3/10"), row("Drops 1")]
        );
    }

    #[test]
    fn takes_the_title_from_the_quest_display_table() {
        let mut data = DataTable::new();
        data.quest_display = Some(QuestDisplayTable::from_entries(Default::default()));
        let log = log(vec![quest(7, true, Vec::new())]);
        assert_eq!(tracker_lines(&log, &data), [title("Unknown Quest")]);
    }

    #[test]
    fn has_no_lines_without_an_active_quest() {
        let log = log(vec![quest(1, false, vec![objective("Poring", 1, 2)])]);
        assert!(tracker_lines(&log, &DataTable::new()).is_empty());
    }

    struct Harness {
        win: QuestTrackerWindow,
        log: QuestLog,
        state: StateCache,
    }

    struct Built {
        pointer_taken: bool,
        on_button: bool,
        events: usize,
        drew: bool,
    }

    impl Harness {
        fn new(log: QuestLog) -> Self {
            Self {
                win: QuestTrackerWindow::new(),
                log,
                state: StateCache::new(),
            }
        }

        fn frame(&mut self, (x, y): (f32, f32), clicked: bool) -> Built {
            let mut character = Character::new();
            let data = DataTable::new();
            let mut ctx = UiContext::new(800.0, 600.0);
            ctx.mouse_x = x;
            ctx.mouse_y = y;
            ctx.mouse_clicked = clicked;
            let mut ui = test_frame(&mut ctx, &mut self.state);
            let z_order = ui.get_z_order();
            ui.compute_hovered_window(&z_order);
            let mut build_ctx = BuildCtx::test(&mut character, &data);
            build_ctx.quest_log = &self.log;
            let events = self.win.build(&mut ui, &mut build_ctx).len();
            Built {
                pointer_taken: ui.any_hovered,
                on_button: ui.any_interactive_hovered,
                events,
                drew: !ui.draw_calls.is_empty(),
            }
        }
    }

    #[test]
    fn is_hidden_without_an_active_quest() {
        let mut h = Harness::new(log(vec![quest(1, false, Vec::new())]));
        for _ in 0..2 {
            let built = h.frame(IN_HEADER, true);
            assert!(!built.pointer_taken);
            assert!(!built.drew);
            assert_eq!(built.events, 0);
        }
        assert!(!h.win.collapsed);
    }

    #[test]
    fn clicking_the_header_collapses_then_expands_without_events() {
        let mut h = Harness::new(one_hunt());
        let first = h.frame(IN_HEADER, true);
        assert!(h.win.collapsed);
        assert!(first.on_button);
        assert_eq!(first.events, 0);

        let second = h.frame(IN_HEADER, true);
        assert!(!h.win.collapsed);
        assert_eq!(second.events, 0);
    }

    #[test]
    fn the_rows_take_the_pointer_but_do_not_toggle() {
        let mut h = Harness::new(one_hunt());
        let built = h.frame(IN_BODY, true);
        assert!(built.pointer_taken);
        assert!(!built.on_button);
        assert!(!h.win.collapsed);
        assert!(!h.frame(BELOW_PANEL, true).pointer_taken);
    }

    #[test]
    fn a_collapsed_panel_covers_only_its_header() {
        let mut h = Harness::new(one_hunt());
        h.frame(IN_HEADER, true);
        assert!(h.frame(IN_HEADER, false).pointer_taken);
        assert!(!h.frame(IN_BODY, false).pointer_taken);
    }

    #[test]
    fn a_window_covering_the_header_takes_the_click() {
        const COVER: WidgetId = WidgetId(9000);
        let mut win = QuestTrackerWindow::new();
        let quests = one_hunt();
        let mut character = Character::new();
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = IN_HEADER.0;
        ctx.mouse_y = IN_HEADER.1;

        {
            let mut ui = test_frame(&mut ctx, &mut state);
            let z_order = ui.get_z_order();
            ui.compute_hovered_window(&z_order);
            let mut build_ctx = BuildCtx::test(&mut character, &data);
            build_ctx.quest_log = &quests;
            win.build(&mut ui, &mut build_ctx);
            ui.window_fixed(COVER, 100.0, 100.0, 560.0, 150.0);
        }

        ctx.mouse_clicked = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        let z_order = ui.get_z_order();
        ui.compute_hovered_window(&z_order);
        ui.window_fixed(COVER, 100.0, 100.0, 560.0, 150.0);
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        build_ctx.quest_log = &quests;
        win.build(&mut ui, &mut build_ctx);
        assert!(!ui.any_hovered);
        assert!(!win.collapsed);
    }
}

/// RO QA adversarial tests (PL-35): anchoring on other screen widths, the
/// height formula at the line cap, and clipping of long names.
#[cfg(test)]
mod qa_tests {
    use super::*;
    use ragnarok_game::character::Character;
    use ragnarok_game::quest::{Quest, QuestObjective};
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    struct Built {
        pointer_taken: bool,
        text_right_edge: f32,
    }

    fn frame(
        win: &mut QuestTrackerWindow,
        state: &mut StateCache,
        log: &QuestLog,
        screen_w: f32,
        (x, y): (f32, f32),
        clicked: bool,
    ) -> Built {
        let mut character = Character::new();
        let data = DataTable::new();
        let mut ctx = UiContext::new(screen_w, 720.0);
        ctx.mouse_x = x;
        ctx.mouse_y = y;
        ctx.mouse_clicked = clicked;
        let mut ui = test_frame(&mut ctx, state);
        let z_order = ui.get_z_order();
        ui.compute_hovered_window(&z_order);
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        build_ctx.quest_log = log;
        assert!(win.build(&mut ui, &mut build_ctx).is_empty());
        let text_right_edge = ui
            .draw_calls
            .iter()
            .filter(|c| matches!(c.texture, TextureRef::FontAtlas))
            .flat_map(|c| &c.vertices)
            .map(|v| v.position[0])
            .fold(f32::MIN, f32::max);
        Built {
            pointer_taken: ui.any_hovered,
            text_right_edge,
        }
    }

    fn objective(name: &str, current: i16, required: i16) -> QuestObjective {
        QuestObjective {
            mob_id: 1002,
            name: name.to_string(),
            current,
            required,
        }
    }

    fn full_log() -> QuestLog {
        let quests = (1..=4)
            .map(|id| Quest {
                id,
                active: true,
                end_time: None,
                objectives: vec![
                    objective("Poring", 1, 10),
                    objective("Lunatic", 2, 10),
                    objective("Fabre", 3, 10),
                ],
            })
            .collect();
        QuestLog { quests }
    }

    #[test]
    fn qa_panel_stays_anchored_to_the_right_edge_on_a_wide_screen() {
        // 1280 wide: panel x = 1280 - 48 - 200 = 1032.
        let log = full_log();
        let mut win = QuestTrackerWindow::new();
        let mut state = StateCache::new();
        let built = frame(&mut win, &mut state, &log, 1280.0, (1040.0, 165.0), true);
        assert!(built.pointer_taken);
        assert!(
            win.collapsed,
            "header click at the 1280 px anchor must toggle"
        );

        let mut win = QuestTrackerWindow::new();
        let mut state = StateCache::new();
        let built = frame(&mut win, &mut state, &log, 1280.0, (1025.0, 165.0), true);
        assert!(!built.pointer_taken, "left of the panel is the world");
        assert!(!win.collapsed);
    }

    #[test]
    fn qa_height_at_the_cap_is_22_plus_16_per_line() {
        // 3 quests x (title + 2 objectives) = 9 lines: 156 + 22 + 144 = 322.
        let log = full_log();
        assert_eq!(tracker_lines(&log, &DataTable::new()).len(), 9);
        let mut win = QuestTrackerWindow::new();
        let mut state = StateCache::new();
        assert!(frame(&mut win, &mut state, &log, 800.0, (600.0, 321.0), false).pointer_taken);
        assert!(!frame(&mut win, &mut state, &log, 800.0, (600.0, 323.0), false).pointer_taken);
        assert!(!win.collapsed, "a body click must not toggle");
    }

    #[test]
    fn qa_long_names_are_cut_at_the_panel_edge() {
        let long = "Abysmal Knight of the Glast Heim Underground Prison".repeat(3);
        let log = QuestLog {
            quests: vec![Quest {
                id: 9,
                active: true,
                end_time: None,
                objectives: vec![objective(&long, 1, 99)],
            }],
        };
        let mut win = QuestTrackerWindow::new();
        let mut state = StateCache::new();
        let built = frame(&mut win, &mut state, &log, 800.0, (0.0, 0.0), false);
        // Panel right edge 752, text padding 6.
        assert!(
            built.text_right_edge <= 746.0 + 0.01,
            "text reaches x = {}",
            built.text_right_edge
        );
    }
}
