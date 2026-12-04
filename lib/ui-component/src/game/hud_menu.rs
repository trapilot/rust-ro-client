//! wuxia-style column of buttons on the right edge that opens the main windows.

use crate::helper::wuxia_hud::hud_button;
use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::event::GameEvent;
use ragnarok_game::keybinding::HotkeyAction;
use ragnarok_ui::frame::{UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub const HUD_MENU_WINDOW_ID: WidgetId = WidgetId(6100);
const BUTTON_BASE_ID: u32 = 6101;

const BUTTON_SIZE: f32 = 36.0;
const BUTTON_GAP: f32 = 4.0;
const EDGE_MARGIN: f32 = 6.0;

/// Label, tooltip and shortcut of each button, top to bottom. `None` opens the
/// system menu, which has no shortcut action.
const BUTTONS: [(&str, &str, Option<HotkeyAction>); 9] = [
    ("Ch", "Character", Some(HotkeyAction::ToggleStatus)),
    ("Eq", "Equipment", Some(HotkeyAction::ToggleEquipment)),
    ("It", "Inventory", Some(HotkeyAction::ToggleInventory)),
    ("Sk", "Skills", Some(HotkeyAction::ToggleSkillTree)),
    ("Qu", "Quests", Some(HotkeyAction::ToggleQuest)),
    ("Pa", "Party", Some(HotkeyAction::ToggleParty)),
    ("Gu", "Guild", Some(HotkeyAction::ToggleGuild)),
    ("Wm", "World map", Some(HotkeyAction::ToggleWorldMap)),
    ("Op", "Options", None),
];
const BUTTON_COUNT: usize = BUTTONS.len();
const COLUMN_H: f32 = BUTTON_COUNT as f32 * BUTTON_SIZE + (BUTTON_COUNT - 1) as f32 * BUTTON_GAP;

#[derive(Default)]
pub struct HudMenuWindow {
    pub has_grf_textures: bool,
}

impl HudMenuWindow {
    pub fn new() -> Self {
        Self {
            has_grf_textures: false,
        }
    }
}

/// The whole column, gaps included: right edge, vertically centered.
fn column_rect(screen_w: f32, screen_h: f32) -> Rect {
    Rect::new(
        screen_w - EDGE_MARGIN - BUTTON_SIZE,
        ((screen_h - COLUMN_H) / 2.0).floor(),
        BUTTON_SIZE,
        COLUMN_H,
    )
}

fn button_rect(index: usize, screen_w: f32, screen_h: f32) -> Rect {
    let column = column_rect(screen_w, screen_h);
    let y = column.y + index as f32 * (BUTTON_SIZE + BUTTON_GAP);
    Rect::new(column.x, y, BUTTON_SIZE, BUTTON_SIZE)
}

/// Anchor for `UiFrame::tooltip` that puts the box left of `button`: the column
/// sits on the right edge, where the default placement would leave the screen.
fn tooltip_anchor(button: Rect, text_w: f32, line_h: f32) -> (f32, f32) {
    // `UiFrame::tooltip` draws its box from anchor + (8, 8), `text_w + 8` wide
    // and `line_h + 8` tall.
    let x = button.x - BUTTON_GAP - text_w - 16.0;
    let y = button.y + (button.h - (line_h + 8.0)) / 2.0 - 8.0;
    (x, y)
}

impl Window for HudMenuWindow {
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

impl InGameWindow for HudMenuWindow {
    fn build(&mut self, ui: &mut UiFrame, _ctx: &mut BuildCtx) -> Vec<GameEvent> {
        let (screen_w, screen_h) = (ui.ctx.screen_width, ui.ctx.screen_height);
        let column = column_rect(screen_w, screen_h);
        // Registered as a window so it takes part in occlusion; interacting with
        // the whole column keeps clicks in the gaps away from the world.
        ui.window_fixed(HUD_MENU_WINDOW_ID, column.w, column.h, column.x, column.y);
        ui.interact(HUD_MENU_WINDOW_ID, column);

        let mut events = Vec::new();
        for (index, (label, name, action)) in BUTTONS.into_iter().enumerate() {
            let rect = button_rect(index, screen_w, screen_h);
            let id = WidgetId(BUTTON_BASE_ID + index as u32);
            let response = hud_button(ui, id, rect, label);
            if response.clicked() {
                events.push(match action {
                    Some(action) => GameEvent::HudAction(action),
                    None => GameEvent::ToggleSystemMenu,
                });
            }
            if response.hovered() {
                let text_w = ui.atlas.measure_text(name);
                let (x, y) = tooltip_anchor(rect, text_w, ui.atlas.line_height);
                ui.tooltip(x, y, name);
            }
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ragnarok_game::character::Character;
    use ragnarok_game::data_table::DataTable;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    const SCREEN: (f32, f32) = (1024.0, 768.0);
    /// x of the column's left edge; y of the first button on a 768px screen.
    const LEFT: f32 = 1024.0 - 6.0 - 36.0;
    const TOP: f32 = (768.0 - (9.0 * 36.0 + 8.0 * 4.0)) / 2.0;

    struct Built {
        events: Vec<GameEvent>,
        takes_pointer: bool,
        shows_tooltip: bool,
    }

    fn build_at((x, y): (f32, f32), clicked: bool) -> Built {
        let mut menu = HudMenuWindow::new();
        let mut character = Character::new();
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(SCREEN.0, SCREEN.1);
        ctx.mouse_x = x;
        ctx.mouse_y = y;
        ctx.mouse_clicked = clicked;
        let mut ui = test_frame(&mut ctx, &mut state);
        let events = menu.build(&mut ui, &mut BuildCtx::test(&mut character, &data));
        Built {
            events,
            takes_pointer: ui.any_hovered,
            shows_tooltip: !ui.tooltip_draw_calls.is_empty(),
        }
    }

    fn click_button(index: usize) -> Vec<GameEvent> {
        build_at((LEFT + 18.0, TOP + index as f32 * 40.0 + 18.0), true).events
    }

    #[test]
    fn each_button_opens_its_window_in_column_order() {
        let expected = [
            HotkeyAction::ToggleStatus,
            HotkeyAction::ToggleEquipment,
            HotkeyAction::ToggleInventory,
            HotkeyAction::ToggleSkillTree,
            HotkeyAction::ToggleQuest,
            HotkeyAction::ToggleParty,
            HotkeyAction::ToggleGuild,
            HotkeyAction::ToggleWorldMap,
        ];
        for (index, action) in expected.into_iter().enumerate() {
            let events = click_button(index);
            assert!(
                matches!(events.as_slice(), [GameEvent::HudAction(a)] if *a == action),
                "button {index}: {events:?}"
            );
        }
        let events = click_button(8);
        assert!(
            matches!(events.as_slice(), [GameEvent::ToggleSystemMenu]),
            "{events:?}"
        );
    }

    #[test]
    fn a_click_in_a_gap_emits_nothing_and_does_not_reach_the_world() {
        let gap = build_at((LEFT + 18.0, TOP + 36.0 + 2.0), true);
        assert!(gap.events.is_empty());
        assert!(gap.takes_pointer);
    }

    #[test]
    fn a_click_beside_the_column_is_left_to_the_world() {
        let outside = build_at((LEFT - 10.0, TOP + 18.0), true);
        assert!(outside.events.is_empty());
        assert!(!outside.takes_pointer);
    }

    #[test]
    fn hovering_a_button_shows_a_tooltip_without_emitting() {
        let hover = build_at((LEFT + 18.0, TOP + 18.0), false);
        assert!(hover.shows_tooltip);
        assert!(hover.events.is_empty());
        assert!(!build_at((100.0, 100.0), false).shows_tooltip);
    }

    #[test]
    fn the_nine_buttons_are_on_screen_centered_and_disjoint() {
        let rects: Vec<Rect> = (0..BUTTON_COUNT)
            .map(|i| button_rect(i, SCREEN.0, SCREEN.1))
            .collect();
        assert_eq!(rects.len(), 9);
        for r in &rects {
            assert_eq!((r.x, r.w, r.h), (LEFT, 36.0, 36.0));
            assert!(r.y >= 0.0 && r.y + r.h <= SCREEN.1);
        }
        for pair in rects.windows(2) {
            assert_eq!(pair[1].y - (pair[0].y + pair[0].h), 4.0);
        }
        let below = SCREEN.1 - (rects[8].y + rects[8].h);
        assert!((rects[0].y - below).abs() <= 1.0);
    }

    #[test]
    fn the_tooltip_stays_left_of_its_button() {
        let button = button_rect(0, SCREEN.0, SCREEN.1);
        let (text_w, line_h) = (80.0, 16.0);
        let (x, y) = tooltip_anchor(button, text_w, line_h);
        // `UiFrame::tooltip` draws its box from x + 8 to x + 16 + text_w, and
        // from y + 8 to y + 16 + line_h.
        assert!(x + 16.0 + text_w <= button.x);
        assert_eq!(y + 8.0 + (line_h + 8.0) / 2.0, button.y + button.h / 2.0);
    }

    #[test]
    fn the_menu_never_claims_escape() {
        let mut character = Character::new();
        let data = DataTable::new();
        assert!(!HudMenuWindow::new().wants_escape(&BuildCtx::test(&mut character, &data)));
    }
}
