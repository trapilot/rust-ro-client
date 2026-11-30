use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::data_table::DataTable;
use ragnarok_game::event::GameEvent;
use ragnarok_game::quest::QuestLog;
use ragnarok_ui::frame::{UiFrame, WidgetId};

pub const QUEST_TRACKER_WINDOW_ID: WidgetId = WidgetId(6300);
const HEADER_ID: WidgetId = WidgetId(6301);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackerLine {
    Title(String),
    Objective(String),
}

/// The rows under the tracker header: the first active quests of the log, each
/// followed by its first hunt objectives.
pub fn tracker_lines(_log: &QuestLog, _data: &DataTable) -> Vec<TrackerLine> {
    Vec::new()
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
    fn build(&mut self, _ui: &mut UiFrame, _ctx: &mut BuildCtx) -> Vec<GameEvent> {
        let _ = HEADER_ID;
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
