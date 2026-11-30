use super::homun_skill_window::{HOMUN_SKILL_WINDOW_ID, draw_companion_skill_tooltip};
use super::inventory_window::INV_WINDOW_ID;
use super::mercenary_skill_window::MERCENARY_SKILL_WINDOW_ID;
use super::skill_tree_window::{SKILL_WINDOW_ID, draw_skill_tooltip};
use crate::game::equipment_window::EQ_WINDOW_ID;
use crate::helper::colors;
use crate::helper::dialog_container::DialogContainer;
use crate::helper::jx1_hud::{self, BUTTON_HOVER, PANEL_BORDER_DARK, TEXT, TEXT_GOLD};
use crate::helper::window_chrome::draw_sys_button;
use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::character::Character;
use ragnarok_game::data_table::skill_name_table::format_skill_display_name;
use ragnarok_game::data_table::skill_use_level_table::SkillUseLevelTable;
use ragnarok_game::display_name::format_equipment_display_name;
use ragnarok_game::event::{GameEvent, SkillInfo};
use ragnarok_game::hotkey::{HOTKEY_COLS, HOTKEY_ROWS, HotkeySlotContent};
use ragnarok_game::item::InventoryTab;
use ragnarok_game::skill::{SkillEnum, skill_icon_path};
use ragnarok_game::skill_action::{SkillCaster, skill_caster};
use ragnarok_ui::context::PhysicalKeyCode as KeyCode;
use ragnarok_ui::draw::{self, DrawCall, TextOutline, TextureRef};
use ragnarok_ui::frame::{UiFrame, WidgetId, WindowOrder};
use ragnarok_ui::rect::Rect;

pub const HOTKEY_BAR_WINDOW_ID: WidgetId = WidgetId(1300);
const SLOT_BASE_ID: u32 = 1310;
const CLOSE_BTN_ID: WidgetId = WidgetId(1350);
const RESIZE_ID: WidgetId = WidgetId(1351);
const DESCRIBE_ID: WidgetId = WidgetId(1352);
const DESCRIBE_CLOSE_ID: WidgetId = WidgetId(1353);

const CLOSE_OFF_TEX: &str = ragnarok_resources::ui::basic::SYS_CLOSE_OFF;
const CLOSE_ON_TEX: &str = ragnarok_resources::ui::basic::SYS_CLOSE_ON;
const CAT_PAW_TEX: &str = ragnarok_resources::ui::item::CAT_PAW_HAIRPIN;

const COUNT_OUTLINE_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const ICON_SIZE: f32 = 24.0;
const SLOT_PAD_X: f32 = 16.0;
const SLOT_PAD_Y: f32 = 5.0;
const SLOT_W: f32 = 32.0;
const SLOT_MARGIN: f32 = 2.0;
const ROW_H: f32 = 34.0;
const LABEL_W: f32 = 4.0;
const CLOSE_SIZE: f32 = 12.0;
const RESIZE_SIZE: f32 = 13.0;
const WIN_W: f32 = SLOT_MARGIN + (SLOT_W + SLOT_MARGIN) * HOTKEY_COLS as f32;
/// Gap under the bar, where the EXP bar sits.
const BOTTOM_MARGIN: f32 = 14.0;

/// Physical keys, not the characters they print: a slot keeps its place on the
/// keyboard on every layout.
const ROW1_KEYS: [KeyCode; 9] = [
    KeyCode::F1,
    KeyCode::F2,
    KeyCode::F3,
    KeyCode::F4,
    KeyCode::F5,
    KeyCode::F6,
    KeyCode::F7,
    KeyCode::F8,
    KeyCode::F9,
];
const ROW2_KEYS: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];
const ROW3_KEYS: [KeyCode; 9] = [
    KeyCode::KeyQ,
    KeyCode::KeyW,
    KeyCode::KeyE,
    KeyCode::KeyR,
    KeyCode::KeyT,
    KeyCode::KeyY,
    KeyCode::KeyU,
    KeyCode::KeyI,
    KeyCode::KeyO,
];
const ROW4_KEYS: [KeyCode; 9] = [
    KeyCode::KeyA,
    KeyCode::KeyS,
    KeyCode::KeyD,
    KeyCode::KeyF,
    KeyCode::KeyG,
    KeyCode::KeyH,
    KeyCode::KeyJ,
    KeyCode::KeyK,
    KeyCode::KeyL,
];

fn slot_key(slot: usize) -> Option<KeyCode> {
    let row = match slot / HOTKEY_COLS {
        0 => &ROW1_KEYS,
        1 => &ROW2_KEYS,
        2 => &ROW3_KEYS,
        3 => &ROW4_KEYS,
        _ => return None,
    };
    row.get(slot % HOTKEY_COLS).copied()
}

/// US names of the row key tables, position for position.
const KEY_LABELS: [[&str; HOTKEY_COLS]; HOTKEY_ROWS] = [
    ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9"],
    ["1", "2", "3", "4", "5", "6", "7", "8", "9"],
    ["Q", "W", "E", "R", "T", "Y", "U", "I", "O"],
    ["A", "S", "D", "F", "G", "H", "J", "K", "L"],
];

/// US name of the key bound to `slot`, as shown on the slot itself.
pub fn slot_key_label(slot: usize) -> Option<&'static str> {
    KEY_LABELS
        .get(slot / HOTKEY_COLS)
        .map(|row| row[slot % HOTKEY_COLS])
}

/// Passive skills cost no SP, so they never fit.
fn fits_hotkey_bar(level: i16, sp_cost: i16) -> bool {
    level > 0 && sp_cost > 0
}

/// The key is shown for rows 2-4 only in battle mode: outside it, they trigger
/// nothing.
fn slot_tooltip(key: Option<String>, body: Option<String>) -> Option<String> {
    match (key, body) {
        (Some(key), Some(body)) => Some(format!("[{key}] {body}")),
        (Some(key), None) => Some(format!("[{key}]")),
        (None, body) => body,
    }
}

/// 1px frame along the inside of a slot.
fn draw_slot_frame(ui: &mut UiFrame, r: Rect) {
    for (x, y, w, h) in [
        (r.x, r.y, r.w, 1.0),
        (r.x, r.y + r.h - 1.0, r.w, 1.0),
        (r.x, r.y + 1.0, 1.0, r.h - 2.0),
        (r.x + r.w - 1.0, r.y + 1.0, 1.0, r.h - 2.0),
    ] {
        let (v, idx) = draw::quad_vertices(x, y, w, h, PANEL_BORDER_DARK);
        ui.draw_calls.push(DrawCall {
            vertices: v.to_vec(),
            indices: idx.to_vec(),
            texture: TextureRef::White,
        });
    }
}

/// The bar is anchored: centered, just above the EXP bar.
fn bar_rect(screen_w: f32, screen_h: f32, visible_rows: usize) -> Rect {
    let h = visible_rows as f32 * ROW_H;
    Rect::new(
        ((screen_w - WIN_W) / 2.0).floor(),
        screen_h - BOTTOM_MARGIN - h,
        WIN_W,
        h,
    )
}

/// Top of a row. Row 0 is the bottom one, so adding rows never moves F1-F9.
fn row_y(bar: Rect, row: usize) -> f32 {
    bar.y + bar.h - (row + 1) as f32 * ROW_H
}

fn close_button_rect(bar: Rect, size: f32) -> Rect {
    Rect::new(
        bar.x + bar.w - size - 2.0,
        bar.y + bar.h - size - SLOT_MARGIN,
        size,
        size,
    )
}

fn resize_handle_rect(bar: Rect) -> Rect {
    Rect::new(bar.x + bar.w - RESIZE_SIZE, bar.y, RESIZE_SIZE, RESIZE_SIZE)
}

pub struct HotkeyBarWindow {
    pub has_grf_textures: bool,
    pub chat_is_active: bool,
    /// Mercenary + homunculus skills, refreshed each frame, so companion skills
    /// dragged into a slot can resolve their icon and drop level. IDs are
    /// range-disjoint from player skills, so a flat list needs no source tag.
    pub companion_skills: Vec<SkillInfo>,
    close_size: (f32, f32),
    resize_start: Option<u8>,
    described_skill: Option<(SkillEnum, usize)>,
    tooltip_container: DialogContainer,
}

impl Default for HotkeyBarWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl HotkeyBarWindow {
    pub fn new() -> Self {
        Self {
            has_grf_textures: false,
            chat_is_active: false,
            companion_skills: Vec::new(),
            close_size: (0.0, 0.0),
            resize_start: None,
            described_skill: None,
            tooltip_container: DialogContainer::new(),
        }
    }

    fn slot_icon_path(&self, content: HotkeySlotContent, character: &Character) -> Option<String> {
        match content {
            HotkeySlotContent::Empty => None,
            HotkeySlotContent::Skill { skill, .. } => self
                .learned_skill(skill, character)
                .map(|_| skill_icon_path(skill)),
            HotkeySlotContent::Item { item_id } => character
                .inventory
                .find_by_item_id(item_id)
                .and_then(|item| item.icon_path()),
        }
    }

    /// Learned level and SP cost of a player or companion skill; `None` when it
    /// cannot sit on the bar.
    fn learned_skill(&self, skill: SkillEnum, character: &Character) -> Option<(i16, i16)> {
        character
            .skills
            .get_skill(skill)
            .map(|s| (s.level, s.sp_cost))
            .or_else(|| {
                self.companion_skills
                    .iter()
                    .find(|s| s.skill == skill)
                    .map(|s| (s.level, s.sp_cost))
            })
            .filter(|&(level, sp_cost)| fits_hotkey_bar(level, sp_cost))
    }

    fn slot_count_text(&self, content: HotkeySlotContent, character: &Character) -> Option<String> {
        match content {
            HotkeySlotContent::Empty => None,
            HotkeySlotContent::Skill { level, .. } => {
                if level > 0 {
                    Some(format!("{level}"))
                } else {
                    None
                }
            }
            HotkeySlotContent::Item { item_id } => character
                .inventory
                .find_by_item_id(item_id)
                .map(|item| item.count)
                .filter(|count| *count > 0)
                .map(|count| format!("{count}")),
        }
    }

    fn execute_slot(
        &self,
        index: usize,
        character: &Character,
        use_levels: Option<&SkillUseLevelTable>,
        events: &mut Vec<GameEvent>,
    ) {
        let content = character.hotkeys.get_slot(index);
        match content {
            HotkeySlotContent::Empty => {}
            HotkeySlotContent::Skill { skill, level } => {
                let Some((learned, _)) = self.learned_skill(skill, character) else {
                    return;
                };
                let level = if use_levels.is_some_and(|t| t.supports_level_select(skill)) {
                    level
                } else {
                    learned
                };
                // Always request the skill, even on cooldown: targeting skills
                // still enter cursor mode (the skill-level ring), and the cast
                // itself is gated when the packet would be sent.
                match skill_caster(skill) {
                    SkillCaster::Mercenary => events.push(GameEvent::RequestCompanionUseSkill {
                        is_mercenary: true,
                        skill,
                        level,
                    }),
                    SkillCaster::Homunculus => events.push(GameEvent::RequestCompanionUseSkill {
                        is_mercenary: false,
                        skill,
                        level,
                    }),
                    SkillCaster::Player => events.push(GameEvent::RequestUseSkill { skill, level }),
                }
            }
            HotkeySlotContent::Item { item_id } => {
                if let Some(item) = character.inventory.find_by_item_id(item_id) {
                    if item.is_equipment() {
                        events.push(GameEvent::RequestEquipItem {
                            index: item.index,
                            location: item.equip_location(),
                        });
                    } else {
                        events.push(GameEvent::RequestUseItem { index: item.index });
                    }
                }
            }
        }
    }

    fn describe_close_clicked(
        &self,
        ui: &mut UiFrame,
        rect: Rect,
        has_grf: bool,
        close_size: f32,
    ) -> bool {
        ui.begin_popup_layer(rect);
        ui.interact(DESCRIBE_ID, rect);
        let close_rect = Rect::new(
            rect.x + rect.w - close_size - 3.0,
            rect.y + 3.0,
            close_size,
            close_size,
        );
        let close_resp = ui.interact(DESCRIBE_CLOSE_ID, close_rect);
        if close_resp.hovered() {
            ui.any_interactive_hovered = true;
        }
        draw_sys_button(
            ui,
            close_rect,
            (close_size, close_size),
            close_resp.hovered(),
            has_grf,
            CLOSE_ON_TEX,
            CLOSE_OFF_TEX,
            Some('x'),
        );
        ui.end_popup_layer();
        close_resp.clicked()
    }

    fn handle_drop(
        &self,
        source_id: WidgetId,
        item_index: usize,
        slot_index: usize,
        character: &mut Character,
        use_levels: Option<&SkillUseLevelTable>,
        events: &mut Vec<GameEvent>,
    ) {
        let saved_level = |skill: SkillEnum, level: i16| {
            if use_levels.is_some_and(|t| t.supports_level_select(skill)) {
                level
            } else {
                0
            }
        };
        if source_id == INV_WINDOW_ID || source_id == EQ_WINDOW_ID {
            if let Some(item) = character.inventory.get_item(item_index as u16) {
                if item.tab() == InventoryTab::Etc && !item.is_ammunition() {
                    return;
                }
                let item_id = item.item_id;
                let content = HotkeySlotContent::Item { item_id };
                character.hotkeys.set_slot(slot_index, content);
                events.push(GameEvent::RequestHotkeyChange {
                    index: slot_index as u16,
                    is_skill: false,
                    id: item_id as u32,
                    count: 0,
                });
            }
        } else if source_id == SKILL_WINDOW_ID {
            let skill = SkillEnum::from_id(item_index as u32);
            if let Some(learned) = character
                .skills
                .get_skill(skill)
                .filter(|s| fits_hotkey_bar(s.level, s.sp_cost))
            {
                let level = saved_level(skill, learned.use_level());
                character
                    .hotkeys
                    .set_slot(slot_index, HotkeySlotContent::Skill { skill, level });
                events.push(GameEvent::RequestHotkeyChange {
                    index: slot_index as u16,
                    is_skill: true,
                    id: skill.id(),
                    count: level,
                });
            }
        } else if source_id == MERCENARY_SKILL_WINDOW_ID || source_id == HOMUN_SKILL_WINDOW_ID {
            let skill = SkillEnum::from_id(item_index as u32);
            if let Some(known) = self
                .companion_skills
                .iter()
                .find(|s| s.skill == skill && fits_hotkey_bar(s.level, s.sp_cost))
            {
                let level = saved_level(skill, known.level);
                character
                    .hotkeys
                    .set_slot(slot_index, HotkeySlotContent::Skill { skill, level });
                events.push(GameEvent::RequestHotkeyChange {
                    index: slot_index as u16,
                    is_skill: true,
                    id: skill.id(),
                    count: level,
                });
            }
        } else if source_id == HOTKEY_BAR_WINDOW_ID {
            let src_content = character.hotkeys.get_slot(item_index);
            let dst_content = character.hotkeys.get_slot(slot_index);
            character.hotkeys.set_slot(slot_index, src_content);
            character.hotkeys.set_slot(item_index, dst_content);
            let (is_skill, id, count) = character.hotkeys.to_server_format(slot_index);
            events.push(GameEvent::RequestHotkeyChange {
                index: slot_index as u16,
                is_skill: is_skill != 0,
                id,
                count,
            });
            let (is_skill, id, count) = character.hotkeys.to_server_format(item_index);
            events.push(GameEvent::RequestHotkeyChange {
                index: item_index as u16,
                is_skill: is_skill != 0,
                id,
                count,
            });
        }
    }
}

impl Window for HotkeyBarWindow {
    fn has_grf_textures(&self) -> bool {
        self.has_grf_textures
    }

    fn set_has_grf_textures(&mut self, value: bool) {
        self.has_grf_textures = value;
        self.tooltip_container.has_grf_textures = value;
    }

    fn set_texture_sizes(&mut self, size_fn: &dyn Fn(&str) -> Option<(u32, u32)>) {
        self.tooltip_container.set_texture_sizes(size_fn);
        if let Some(size) = size_fn(CLOSE_OFF_TEX) {
            self.close_size = (size.0 as f32, size.1 as f32);
        }
    }

    fn grf_texture_paths() -> Vec<&'static str> {
        let mut paths = vec![CLOSE_OFF_TEX, CLOSE_ON_TEX, CAT_PAW_TEX];
        paths.extend(DialogContainer::grf_texture_paths());
        paths
    }
}

impl InGameWindow for HotkeyBarWindow {
    fn build(&mut self, ui: &mut UiFrame, ctx: &mut BuildCtx) -> Vec<GameEvent> {
        let character = &mut *ctx.character;
        let data = ctx.data;
        let mut events = Vec::new();

        if ui.ctx.key_f12 {
            if character.hotkeys.visible_rows() == 0 {
                character.hotkeys.set_visible_rows(1);
            } else {
                character.hotkeys.cycle_visibility();
            }
        }

        let visible_rows = character.hotkeys.visible_rows() as usize;
        if visible_rows == 0 {
            return events;
        }

        let win = bar_rect(ui.ctx.screen_width, ui.ctx.screen_height, visible_rows);
        ui.ensure_in_z_order_with(HOTKEY_BAR_WINDOW_ID, WindowOrder::Foreground);
        // Registered as a window so it occludes what is under it; interacting
        // with the whole bar keeps clicks between slots away from the world.
        ui.window_fixed(HOTKEY_BAR_WINDOW_ID, win.w, win.h, win.x, win.y);
        ui.interact(HOTKEY_BAR_WINDOW_ID, win);

        let has_grf = self.has_grf_textures;

        jx1_hud::draw_panel(ui, win);

        let close_size = if has_grf {
            self.close_size.1.max(CLOSE_SIZE)
        } else {
            CLOSE_SIZE
        };
        let close_rect = close_button_rect(win, close_size);
        let close_resp = ui.interact(CLOSE_BTN_ID, close_rect);
        draw_sys_button(
            ui,
            close_rect,
            (close_size, close_size),
            close_resp.hovered(),
            has_grf,
            CLOSE_ON_TEX,
            CLOSE_OFF_TEX,
            Some('x'),
        );
        if close_resp.clicked() {
            character.hotkeys.set_visible_rows(0);
            return events;
        }

        let resize = ui.resize_handle(RESIZE_ID, resize_handle_rect(win));
        if resize.started {
            self.resize_start = Some(visible_rows as u8);
        }
        if resize.dragging
            && let Some(start_rows) = self.resize_start
        {
            let new_rows = (start_rows as f32 - resize.delta_y / ROW_H).round() as i32;
            let new_rows = new_rows.clamp(1, HOTKEY_ROWS as i32) as u8;
            if new_rows != visible_rows as u8 {
                character.hotkeys.set_visible_rows(new_rows);
            }
        }

        for row in 0..visible_rows {
            let row_y = row_y(win, row);

            for col in 0..HOTKEY_COLS {
                let slot_index = row * HOTKEY_COLS + col;
                let slot_id = WidgetId(SLOT_BASE_ID + slot_index as u32);
                let content = character.hotkeys.get_slot(slot_index);

                let cell_x = win.x + SLOT_MARGIN + SLOT_MARGIN + col as f32 * (SLOT_W);
                let cell_y = row_y + SLOT_PAD_Y;
                let cell_rect = Rect::new(
                    cell_x,
                    cell_y,
                    SLOT_W - 2.0 * SLOT_MARGIN,
                    SLOT_W - SLOT_MARGIN * 2.0,
                );

                let resp = ui.interact(slot_id, cell_rect);

                if resp.hovered() {
                    let (v, idx) = draw::quad_vertices(
                        cell_rect.x + 1.0,
                        cell_rect.y,
                        cell_rect.w - 1.0,
                        cell_rect.h - SLOT_MARGIN * 2.0,
                        BUTTON_HOVER,
                    );
                    ui.draw_calls.push(DrawCall {
                        vertices: v.to_vec(),
                        indices: idx.to_vec(),
                        texture: TextureRef::White,
                    });
                }

                if let Some(icon_path) = self.slot_icon_path(content, character) {
                    let (v, idx) = draw::quad_vertices(
                        cell_rect.x + (SLOT_W - ICON_SIZE) / 2.0 - SLOT_MARGIN,
                        cell_rect.y,
                        ICON_SIZE,
                        ICON_SIZE,
                        [1.0; 4],
                    );
                    ui.draw_calls.push(DrawCall {
                        vertices: v.to_vec(),
                        indices: idx.to_vec(),
                        texture: TextureRef::Named(icon_path.clone()),
                    });

                    if let Some(count_text) = self.slot_count_text(content, character) {
                        let text_w = ui.atlas.measure_text(&count_text);
                        let tx = cell_rect.x + ICON_SIZE - text_w;
                        let ty = cell_y + ICON_SIZE + 2.0;
                        if matches!(content, HotkeySlotContent::Skill { .. }) {
                            ui.text_with_outline(
                                tx,
                                ty,
                                &count_text,
                                colors::BLACK,
                                &TextOutline::cross(COUNT_OUTLINE_COLOR),
                            );
                        } else {
                            ui.text(tx + 5.0, ty + 2.5, &count_text, TEXT);
                        }
                    }

                    if let HotkeySlotContent::Skill { skill, .. } = content
                        && character.cooldowns.is_on_cooldown(skill, ui.elapsed_secs)
                    {
                        let icon_x = cell_rect.x + (SLOT_W - ICON_SIZE) / 2.0 - SLOT_MARGIN;
                        let (v, idx) = draw::quad_vertices(
                            icon_x,
                            cell_rect.y,
                            ICON_SIZE,
                            ICON_SIZE,
                            [0.0, 0.0, 0.0, 0.45],
                        );
                        ui.draw_calls.push(DrawCall {
                            vertices: v.to_vec(),
                            indices: idx.to_vec(),
                            texture: TextureRef::White,
                        });
                        if has_grf {
                            let (v, idx) = draw::quad_vertices(
                                icon_x,
                                cell_rect.y,
                                ICON_SIZE,
                                ICON_SIZE,
                                [1.0; 4],
                            );
                            ui.draw_calls.push(DrawCall {
                                vertices: v.to_vec(),
                                indices: idx.to_vec(),
                                texture: TextureRef::Named(CAT_PAW_TEX.to_string()),
                            });
                        }
                        let remaining = character.cooldowns.remaining_secs(skill, ui.elapsed_secs);
                        if remaining > 0.1 {
                            let time_text = if remaining >= 1.0 {
                                format!("{:.0}", remaining)
                            } else {
                                format!("{:.1}", remaining)
                            };
                            let text_w = ui.atlas.measure_text(&time_text);
                            let tx = icon_x + (ICON_SIZE - text_w) / 2.0;
                            let ty = cell_rect.y + ICON_SIZE / 2.0 + 4.0;
                            ui.text(tx, ty, &time_text, [1.0, 1.0, 1.0, 1.0]);
                        }
                    }

                    if resp.double_clicked() {
                        self.execute_slot(
                            slot_index,
                            character,
                            data.skill_use_level.as_ref(),
                            &mut events,
                        );
                    } else if resp.clicked() {
                        ui.drag_source(
                            HOTKEY_BAR_WINDOW_ID,
                            slot_index,
                            Some(icon_path),
                            (ICON_SIZE, ICON_SIZE),
                        );
                    }
                }

                draw_slot_frame(ui, cell_rect);
                if let Some(label) = slot_key_label(slot_index) {
                    ui.text_with_outline(
                        cell_rect.x + 2.0,
                        cell_rect.y + ui.atlas.ascent,
                        label,
                        TEXT_GOLD,
                        &TextOutline::cross(colors::BLACK),
                    );
                }

                if resp.right_clicked() {
                    match content {
                        HotkeySlotContent::Skill { skill, .. } => {
                            self.described_skill = match self.described_skill {
                                Some((shown, _)) if shown == skill => None,
                                _ => Some((skill, slot_index)),
                            };
                        }
                        HotkeySlotContent::Item { item_id } => {
                            if let Some(item) = character.inventory.find_by_item_id(item_id) {
                                events.push(GameEvent::ShowItemInfo { index: item.index });
                            }
                        }
                        HotkeySlotContent::Empty => {}
                    }
                }

                if let Some((source_id, source_item_index)) = ui.drop_zone(cell_rect) {
                    self.handle_drop(
                        source_id,
                        source_item_index,
                        slot_index,
                        character,
                        data.skill_use_level.as_ref(),
                        &mut events,
                    );
                }

                if resp.hovered() {
                    let tooltip = match content {
                        HotkeySlotContent::Skill { skill, level } => {
                            self.learned_skill(skill, character).map(|(_, sp_cost)| {
                                let display =
                                    format_skill_display_name(&skill, data.skill_name.as_ref());
                                if level > 0 {
                                    let sp = data
                                        .skill_use_level
                                        .as_ref()
                                        .and_then(|t| t.sp_at_level(skill, level))
                                        .unwrap_or(0);
                                    format!("{display} Use Lv {level} (Sp : {sp})")
                                } else {
                                    format!("{display} (Sp : {sp_cost})")
                                }
                            })
                        }
                        HotkeySlotContent::Item { item_id } => {
                            let slot_count_table = data.item_slot_count.as_ref();
                            let card_name_table = data.card_name.as_ref();
                            let producers = &character.char_names;
                            character.inventory.find_by_item_id(item_id).map(|item| {
                                let name = format_equipment_display_name(
                                    item,
                                    slot_count_table,
                                    card_name_table,
                                    producers,
                                );
                                if item.count > 1 {
                                    format!("{}: {} ea.", name, item.count)
                                } else {
                                    name
                                }
                            })
                        }
                        HotkeySlotContent::Empty => None,
                    };
                    let key = slot_key(slot_index)
                        .filter(|_| row == 0 || character.hotkeys.battle_mode())
                        .map(|code| ui.ctx.key_labels.display(code));
                    if let Some(text) = slot_tooltip(key, tooltip) {
                        ui.tooltip(cell_x, cell_y - 4.0, &text);
                    }
                }
            }
        }

        if let Some((skill, slot_index)) = self.described_skill {
            let icon_x = win.x
                + SLOT_MARGIN * 2.0
                + (slot_index % HOTKEY_COLS) as f32 * SLOT_W
                + (SLOT_W - ICON_SIZE) / 2.0
                - SLOT_MARGIN;
            let icon_y = row_y(win, slot_index / HOTKEY_COLS) + SLOT_PAD_Y;
            let anchor_x = icon_x + ICON_SIZE / 2.0;
            let anchor_y = icon_y + ICON_SIZE / 2.0;
            let first_tooltip_call = ui.tooltip_draw_calls.len();
            let mut tooltip_rect = if let Some(learned) = character.skills.get_skill(skill) {
                Some(draw_skill_tooltip(
                    ui,
                    &self.tooltip_container,
                    data,
                    learned,
                    anchor_x,
                    anchor_y,
                ))
            } else {
                self.companion_skills
                    .iter()
                    .find(|s| s.skill == skill)
                    .map(|learned| {
                        draw_companion_skill_tooltip(
                            ui,
                            &self.tooltip_container,
                            data,
                            learned,
                            anchor_x,
                            anchor_y,
                        )
                    })
            };
            let mut pinned_calls = ui.tooltip_draw_calls.split_off(first_tooltip_call);
            // The popup always sits above the bar, clear of the slots.
            if let Some(rect) = &mut tooltip_rect {
                let dy = (win.y - rect.h).max(0.0) - rect.y;
                rect.y += dy;
                for vertex in pinned_calls.iter_mut().flat_map(|call| &mut call.vertices) {
                    vertex.position[1] += dy;
                }
            }
            ui.draw_calls.extend(pinned_calls);
            match tooltip_rect {
                Some(rect) => {
                    if self.describe_close_clicked(ui, rect, has_grf, close_size) {
                        self.described_skill = None;
                    }
                }
                None => self.described_skill = None,
            }
        }

        let f_keys = [
            ui.ctx.key_f1,
            ui.ctx.key_f2,
            ui.ctx.key_f3,
            ui.ctx.key_f4,
            ui.ctx.key_f5,
            ui.ctx.key_f6,
            ui.ctx.key_f7,
            ui.ctx.key_f8,
            ui.ctx.key_f9,
        ];
        for (i, &pressed) in f_keys.iter().enumerate() {
            if pressed {
                self.execute_slot(i, character, data.skill_use_level.as_ref(), &mut events);
            }
        }

        let modified = ui.ctx.alt_pressed || ui.ctx.ctrl_pressed;
        if character.hotkeys.battle_mode() && !self.chat_is_active && !modified {
            for &code in &ui.ctx.pressed_codes {
                if let Some(col) = ROW2_KEYS.iter().position(|&c| c == code) {
                    if visible_rows > 1 {
                        self.execute_slot(
                            HOTKEY_COLS + col,
                            character,
                            data.skill_use_level.as_ref(),
                            &mut events,
                        );
                    }
                } else if let Some(col) = ROW3_KEYS.iter().position(|&c| c == code) {
                    if visible_rows > 2 {
                        self.execute_slot(
                            HOTKEY_COLS * 2 + col,
                            character,
                            data.skill_use_level.as_ref(),
                            &mut events,
                        );
                    }
                } else if let Some(col) = ROW4_KEYS.iter().position(|&c| c == code)
                    && visible_rows > 3
                {
                    self.execute_slot(
                        HOTKEY_COLS * 3 + col,
                        character,
                        data.skill_use_level.as_ref(),
                        &mut events,
                    );
                }
            }
        }

        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use models::enums::item::ItemType;
    use ragnarok_game::character::Character;
    use ragnarok_game::data_table::DataTable;
    use ragnarok_game::hotkey::HOTKEY_TOTAL;
    use ragnarok_game::item::Item;
    use ragnarok_game::skill::{SkillData, SkillTargetType};
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::key_layout::KeyLabels;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    fn potion(index: u16, count: i16) -> Item {
        Item {
            index,
            item_id: 501,
            item_type: ItemType::Healing,
            count,
            is_identified: true,
            is_damaged: false,
            refining_level: 0,
            slot: [0; 4],
            location: 0,
            wear_state: 0,
            name: "Red Potion".into(),
            resource_name: None,
        }
    }

    fn merc_skill(skill: SkillEnum, level: i16) -> SkillInfo {
        SkillInfo {
            skill,
            level,
            sp_cost: 12,
            attack_range: 9,
            upgradable: false,
            skill_target_type: SkillTargetType::Target,
        }
    }

    fn learn(character: &mut Character, skill: SkillEnum, level: i16, sp_cost: i16) {
        character.skills.add_skill(SkillData {
            skill,
            level,
            selected_level: level,
            sp_cost,
            attack_range: 9,
            upgradable: false,
            skill_target_type: SkillTargetType::Target,
        });
    }

    #[test]
    fn slot_key_label_names_the_key_of_every_slot() {
        assert_eq!(slot_key_label(0), Some("F1"));
        assert_eq!(slot_key_label(9), Some("1"));
        assert_eq!(slot_key_label(18), Some("Q"));
        assert_eq!(slot_key_label(27), Some("A"));
        assert_eq!(slot_key_label(HOTKEY_TOTAL - 1), Some("L"));
        assert_eq!(slot_key_label(HOTKEY_TOTAL), None);
        assert_eq!(slot_key_label(usize::MAX), None);
    }

    /// The painted label and the key that triggers the slot must not drift apart.
    #[test]
    fn slot_key_label_matches_the_bound_key() {
        let us = KeyLabels::from_map(std::collections::HashMap::new());
        for slot in 0..HOTKEY_TOTAL {
            assert_eq!(
                slot_key_label(slot).map(str::to_string),
                slot_key(slot).map(|code| us.display(code)),
                "slot {slot}"
            );
        }
    }

    #[test]
    fn slot_labels_follow_the_resolved_layout() {
        let labels = KeyLabels::from_map(std::collections::HashMap::from([
            (KeyCode::KeyQ, "a".to_string()),
            (KeyCode::Digit1, "&".to_string()),
        ]));

        let row3 = slot_key(HOTKEY_COLS * 2).unwrap();
        assert_eq!(
            slot_tooltip(Some(labels.display(row3)), Some("Fire Bolt Lv.5".into())),
            Some("[A] Fire Bolt Lv.5".to_string())
        );

        let row2 = slot_key(HOTKEY_COLS).unwrap();
        assert_eq!(
            slot_tooltip(Some(labels.display(row2)), None),
            Some("[&]".to_string())
        );

        // Unresolved keys keep the US name of the position.
        let row1 = slot_key(0).unwrap();
        assert_eq!(labels.display(row1), "F1");
        assert_eq!(
            slot_tooltip(None, Some("Red Potion".into())),
            Some("Red Potion".to_string())
        );
    }

    #[test]
    fn battle_mode_rows_trigger_on_the_physical_key() {
        let mut bar = HotkeyBarWindow::new();
        let mut character = Character::new();
        character.inventory.add_item(potion(7, 3));
        character.hotkeys.set_visible_rows(3);
        character
            .hotkeys
            .set_slot(HOTKEY_COLS * 2, HotkeySlotContent::Item { item_id: 501 });
        character.hotkeys.toggle_battle_mode();

        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.pressed_codes = vec![KeyCode::KeyQ];
        let mut ui = test_frame(&mut ctx, &mut state);
        let events = bar.build(
            &mut ui,
            &mut crate::BuildCtx::test(&mut character, &DataTable::default()),
        );

        assert!(matches!(
            events.as_slice(),
            [GameEvent::RequestUseItem { index: 7 }]
        ));

        // Alt+Q belongs to the equipment window, not to the slot under Q.
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.pressed_codes = vec![KeyCode::KeyQ];
        ctx.alt_pressed = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        let events = bar.build(
            &mut ui,
            &mut crate::BuildCtx::test(&mut character, &DataTable::default()),
        );
        assert!(events.is_empty());
    }

    #[test]
    fn right_clicking_a_slot_toggles_the_skill_tooltip_or_asks_for_item_info() {
        let mut bar = HotkeyBarWindow::new();
        let mut character = Character::new();
        character.inventory.add_item(potion(9, 3));
        learn(&mut character, SkillEnum::MgFirebolt, 5, 12);
        character.hotkeys.set_visible_rows(1);
        character.hotkeys.set_slot(
            0,
            HotkeySlotContent::Skill {
                skill: SkillEnum::MgFirebolt,
                level: 0,
            },
        );
        character
            .hotkeys
            .set_slot(1, HotkeySlotContent::Item { item_id: 501 });

        let mut state = StateCache::new();
        let mut frame = |right_click_col: Option<usize>, character: &mut Character| {
            let mut ctx = UiContext::new(800.0, 600.0);
            ctx.mouse_y = 590.0;
            if let Some(col) = right_click_col {
                ctx.mouse_x =
                    (800.0 - WIN_W) / 2.0 + 2.0 * SLOT_MARGIN + col as f32 * SLOT_W + 10.0;
                ctx.mouse_y = 600.0 - 14.0 - ROW_H + SLOT_PAD_Y + 10.0;
                ctx.mouse_right_clicked = true;
            }
            let mut ui = test_frame(&mut ctx, &mut state);
            let events = bar.build(
                &mut ui,
                &mut crate::BuildCtx::test(character, &DataTable::default()),
            );
            (
                events,
                ui.draw_calls.len(),
                ui.tooltip_draw_calls.is_empty(),
            )
        };

        let (_, closed_calls, _) = frame(None, &mut character);
        assert!(frame(Some(0), &mut character).0.is_empty());
        let (_, pinned_calls, no_overlay) = frame(None, &mut character);
        assert!(pinned_calls > closed_calls);
        assert!(no_overlay, "the pinned tooltip must stay under the cursor");
        frame(Some(0), &mut character);
        assert_eq!(frame(None, &mut character).1, closed_calls);

        assert!(matches!(
            frame(Some(1), &mut character).0.as_slice(),
            [GameEvent::ShowItemInfo { index: 9 }]
        ));
    }

    #[test]
    fn dropping_mercenary_skill_assigns_and_persists_slot() {
        let mut bar = HotkeyBarWindow::new();
        bar.companion_skills = vec![merc_skill(SkillEnum::MsBash, 5)];
        let mut character = Character::new();
        let mut events = Vec::new();

        bar.handle_drop(
            MERCENARY_SKILL_WINDOW_ID,
            SkillEnum::MsBash.id() as usize,
            3,
            &mut character,
            None,
            &mut events,
        );

        assert_eq!(
            character.hotkeys.get_slot(3),
            HotkeySlotContent::Skill {
                skill: SkillEnum::MsBash,
                level: 0,
            }
        );
        assert!(matches!(
            events.as_slice(),
            [GameEvent::RequestHotkeyChange {
                index: 3,
                is_skill: true,
                id: 8201,
                count: 0,
            }]
        ));
    }

    #[test]
    fn a_fixed_level_skill_keeps_its_saved_level_but_casts_at_the_learned_one() {
        let bar = HotkeyBarWindow::new();
        let use_levels = SkillUseLevelTable::from_entries(std::collections::HashMap::from([(
            "SM_BASH".to_string(),
            vec![8; 10],
        )]));
        let mut character = Character::new();
        learn(&mut character, SkillEnum::AmAcidterror, 5, 15);
        learn(&mut character, SkillEnum::SmBash, 10, 8);
        character.hotkeys.set_from_server(&[
            (1, SkillEnum::AmAcidterror.id(), 1),
            (1, SkillEnum::SmBash.id(), 3),
        ]);

        assert_eq!(
            bar.slot_count_text(character.hotkeys.get_slot(0), &character),
            Some("1".to_string())
        );

        let mut events = Vec::new();
        bar.execute_slot(0, &character, Some(&use_levels), &mut events);
        bar.execute_slot(1, &character, Some(&use_levels), &mut events);
        assert!(matches!(
            events.as_slice(),
            [
                GameEvent::RequestUseSkill {
                    skill: SkillEnum::AmAcidterror,
                    level: 5,
                },
                GameEvent::RequestUseSkill {
                    skill: SkillEnum::SmBash,
                    level: 3,
                },
            ]
        ));

        let mut events = Vec::new();
        bar.handle_drop(
            SKILL_WINDOW_ID,
            SkillEnum::AmAcidterror.id() as usize,
            2,
            &mut character,
            Some(&use_levels),
            &mut events,
        );
        assert_eq!(
            bar.slot_count_text(character.hotkeys.get_slot(2), &character),
            None
        );
        assert!(matches!(
            events.as_slice(),
            [GameEvent::RequestHotkeyChange {
                index: 2,
                count: 0,
                ..
            }]
        ));
    }

    #[test]
    fn an_unlearned_or_passive_skill_stays_saved_but_off_the_bar() {
        let bar = HotkeyBarWindow::new();
        let mut character = Character::new();
        learn(&mut character, SkillEnum::AmAcidterror, 0, 0);
        learn(&mut character, SkillEnum::SmSword, 10, 0);
        character
            .hotkeys
            .set_from_server(&[(1, SkillEnum::AmAcidterror.id(), 1)]);

        assert_eq!(
            bar.slot_icon_path(character.hotkeys.get_slot(0), &character),
            None
        );
        let mut events = Vec::new();
        bar.execute_slot(0, &character, None, &mut events);
        assert!(events.is_empty());

        bar.handle_drop(
            SKILL_WINDOW_ID,
            SkillEnum::SmSword.id() as usize,
            1,
            &mut character,
            None,
            &mut events,
        );
        assert!(events.is_empty());
        assert_eq!(character.hotkeys.get_slot(1), HotkeySlotContent::Empty);

        learn(&mut character, SkillEnum::AmAcidterror, 1, 15);
        assert!(
            bar.slot_icon_path(character.hotkeys.get_slot(0), &character)
                .is_some()
        );
        assert_eq!(
            bar.slot_count_text(character.hotkeys.get_slot(0), &character),
            Some("1".to_string())
        );
    }

    #[test]
    fn executing_a_companion_skill_hotkey_commands_the_companion() {
        let mut bar = HotkeyBarWindow::new();
        bar.companion_skills = vec![merc_skill(SkillEnum::MsBash, 5)];
        let mut character = Character::new();
        learn(&mut character, SkillEnum::SmBash, 10, 8);
        character.hotkeys.set_slot(
            0,
            HotkeySlotContent::Skill {
                skill: SkillEnum::MsBash,
                level: 5,
            },
        );
        character.hotkeys.set_slot(
            1,
            HotkeySlotContent::Skill {
                skill: SkillEnum::SmBash,
                level: 1,
            },
        );

        let mut events = Vec::new();
        bar.execute_slot(0, &character, None, &mut events);
        assert!(matches!(
            events.as_slice(),
            [GameEvent::RequestCompanionUseSkill {
                is_mercenary: true,
                skill: SkillEnum::MsBash,
                ..
            }]
        ));

        // A player skill on a hotkey still casts from the main character.
        let mut events = Vec::new();
        bar.execute_slot(1, &character, None, &mut events);
        assert!(matches!(
            events.as_slice(),
            [GameEvent::RequestUseSkill {
                skill: SkillEnum::SmBash,
                ..
            }]
        ));
    }

    #[test]
    fn an_item_hotkey_survives_the_server_reindexing_the_inventory() {
        let bar = HotkeyBarWindow::new();
        let mut character = Character::new();
        character.inventory.add_item(potion(12, 25));

        let mut events = Vec::new();
        bar.handle_drop(INV_WINDOW_ID, 12, 4, &mut character, None, &mut events);
        assert!(matches!(
            events.as_slice(),
            [GameEvent::RequestHotkeyChange {
                index: 4,
                is_skill: false,
                id: 501,
                count: 0,
            }]
        ));

        let persisted = character.hotkeys.to_server_format(4);
        let mut relogged = Character::new();
        relogged.inventory.add_item(potion(3, 25));
        relogged
            .hotkeys
            .set_from_server(&[(0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), persisted]);

        let mut events = Vec::new();
        bar.execute_slot(4, &relogged, None, &mut events);
        assert!(matches!(
            events.as_slice(),
            [GameEvent::RequestUseItem { index: 3 }]
        ));
        assert_eq!(
            bar.slot_count_text(relogged.hotkeys.get_slot(4), &relogged),
            Some("25".to_string())
        );

        // Nothing is drawn for an item the character no longer owns.
        let empty = Character::new();
        assert_eq!(
            bar.slot_count_text(HotkeySlotContent::Item { item_id: 501 }, &empty),
            None
        );
    }

    // Geometry on 800x600: the 308px bar starts at x = 246 and ends at y = 586.
    const BAR_X: f32 = 246.0;
    const BAR_BOTTOM: f32 = 586.0;

    /// Center of the slot in `column` of the `row`-th row counted from the bottom.
    fn slot_center(row: usize, column: usize) -> (f32, f32) {
        (
            BAR_X + 4.0 + column as f32 * 32.0 + 14.0,
            BAR_BOTTOM - (row + 1) as f32 * 34.0 + 5.0 + 14.0,
        )
    }

    #[derive(Clone, Copy, Default)]
    struct Mouse {
        clicked: bool,
        right_clicked: bool,
        down: bool,
    }

    const HOVER: Mouse = Mouse {
        clicked: false,
        right_clicked: false,
        down: false,
    };
    const PRESS: Mouse = Mouse {
        clicked: true,
        right_clicked: false,
        down: true,
    };
    const HOLD: Mouse = Mouse {
        clicked: false,
        right_clicked: false,
        down: true,
    };
    const RIGHT_CLICK: Mouse = Mouse {
        clicked: false,
        right_clicked: true,
        down: false,
    };

    /// A bar with the potion at index 1 on slot 0 and another at index 2 on slot 9.
    struct Bench {
        bar: HotkeyBarWindow,
        character: Character,
        state: StateCache,
        screen: (f32, f32),
    }

    impl Bench {
        fn on_screen(rows: u8, screen: (f32, f32)) -> Self {
            Self {
                screen,
                ..Self::new(rows)
            }
        }

        fn new(rows: u8) -> Self {
            let mut character = Character::new();
            character.inventory.add_item(potion(1, 3));
            character.inventory.add_item(Item {
                item_id: 502,
                ..potion(2, 3)
            });
            character.hotkeys.set_visible_rows(rows);
            character
                .hotkeys
                .set_slot(0, HotkeySlotContent::Item { item_id: 501 });
            character
                .hotkeys
                .set_slot(HOTKEY_COLS, HotkeySlotContent::Item { item_id: 502 });
            Self {
                bar: HotkeyBarWindow::new(),
                character,
                state: StateCache::new(),
                screen: (800.0, 600.0),
            }
        }

        /// Builds one frame and returns the events and whether the pointer was taken.
        fn frame(&mut self, (x, y): (f32, f32), mouse: Mouse) -> (Vec<GameEvent>, bool) {
            let mut ctx = UiContext::new(self.screen.0, self.screen.1);
            ctx.mouse_x = x;
            ctx.mouse_y = y;
            ctx.mouse_clicked = mouse.clicked;
            ctx.mouse_right_clicked = mouse.right_clicked;
            ctx.mouse_down = mouse.down;
            let mut ui = test_frame(&mut ctx, &mut self.state);
            // As in the game loop: last frame's popup layers block what is under them.
            let z_order = ui.get_z_order();
            ui.compute_hovered_window(&z_order);
            let events = self.bar.build(
                &mut ui,
                &mut crate::BuildCtx::test(&mut self.character, &DataTable::default()),
            );
            (events, ui.any_hovered)
        }

        /// Item index asked about by a right click at `point`.
        fn item_at(&mut self, point: (f32, f32)) -> Option<u16> {
            match self.frame(point, RIGHT_CLICK).0.as_slice() {
                [GameEvent::ShowItemInfo { index }] => Some(*index),
                [] => None,
                other => panic!("{other:?}"),
            }
        }

        /// Top and bottom of what the pinned popup adds to the bar's drawing.
        fn popup_extent(&mut self) -> (f32, f32) {
            let pinned = self.bar.described_skill.take();
            let bar_only = self.draw_vertex_ys().1;
            self.bar.described_skill = pinned;
            assert!(self.bar.described_skill.is_some(), "no skill is pinned");
            let (ys, _) = self.draw_vertex_ys();
            ys[bar_only..]
                .iter()
                .flatten()
                .fold((f32::MAX, f32::MIN), |(top, bottom), &y| {
                    (top.min(y), bottom.max(y))
                })
        }

        /// Vertex heights of each draw call of one idle frame, and their number.
        fn draw_vertex_ys(&mut self) -> (Vec<Vec<f32>>, usize) {
            let mut ctx = UiContext::new(self.screen.0, self.screen.1);
            let mut ui = test_frame(&mut ctx, &mut self.state);
            self.bar.build(
                &mut ui,
                &mut crate::BuildCtx::test(&mut self.character, &DataTable::default()),
            );
            let ys: Vec<Vec<f32>> = ui
                .draw_calls
                .iter()
                .map(|call| call.vertices.iter().map(|v| v.position[1]).collect())
                .collect();
            let calls = ys.len();
            (ys, calls)
        }

        /// Pins the popup of a Fire Bolt placed on `slot` by right clicking it.
        fn pin_skill_on(&mut self, slot: usize) {
            learn(&mut self.character, SkillEnum::MgFirebolt, 5, 12);
            self.character.hotkeys.set_slot(
                slot,
                HotkeySlotContent::Skill {
                    skill: SkillEnum::MgFirebolt,
                    level: 0,
                },
            );
            let bar = bar_rect(self.screen.0, self.screen.1, self.rows().into());
            let center = (
                bar.x + 4.0 + (slot % HOTKEY_COLS) as f32 * 32.0 + 14.0,
                row_y(bar, slot / HOTKEY_COLS) + 5.0 + 14.0,
            );
            self.frame(center, RIGHT_CLICK);
            assert!(self.bar.described_skill.is_some());
        }

        fn rows(&self) -> u8 {
            self.character.hotkeys.visible_rows()
        }

        /// Presses the resize handle and moves the pointer by `dy` while held.
        fn drag_handle_by(&mut self, dy: f32) {
            let top = BAR_BOTTOM - self.rows() as f32 * 34.0;
            let handle = (BAR_X + 308.0 - 6.0, top + 6.0);
            self.frame(handle, PRESS);
            self.frame((handle.0, handle.1 + dy), HOLD);
            self.frame((handle.0, handle.1 + dy), HOVER);
        }
    }

    #[test]
    fn the_bar_is_centered_with_its_bottom_above_the_exp_bar() {
        let bar = bar_rect(1024.0, 768.0, 1);
        assert!((bar.x - (1024.0 - (bar.x + bar.w))).abs() <= 1.0);
        assert_eq!((bar.w, bar.h), (WIN_W, ROW_H));
        assert_eq!(bar.y + bar.h, 768.0 - 14.0);
    }

    #[test]
    fn row_zero_is_the_bottom_row_and_the_second_row_sits_above_it() {
        let mut bench = Bench::new(2);
        assert_eq!(bench.item_at(slot_center(0, 0)), Some(1));
        assert_eq!(bench.item_at(slot_center(1, 0)), Some(2));
    }

    #[test]
    fn adding_a_row_does_not_move_slot_zero() {
        let mut bench = Bench::new(1);
        assert_eq!(bench.item_at(slot_center(0, 0)), Some(1));
        assert_eq!(bench.item_at(slot_center(1, 0)), None);

        bench.character.hotkeys.set_visible_rows(2);

        assert_eq!(bench.item_at(slot_center(0, 0)), Some(1));
        assert_eq!(bench.item_at(slot_center(1, 0)), Some(2));
    }

    #[test]
    fn the_bar_cannot_be_dragged_away() {
        let mut bench = Bench::new(1);
        // The free column right of the slots, between the two buttons.
        let background = (BAR_X + 292.0, BAR_BOTTOM - 17.0);
        bench.frame(background, PRESS);
        bench.frame((100.0, 100.0), HOLD);
        bench.frame((100.0, 100.0), HOVER);

        assert_eq!(bench.item_at(slot_center(0, 0)), Some(1));
    }

    #[test]
    fn the_bar_keeps_the_pointer_from_the_world_only_inside_its_rect() {
        let mut bench = Bench::new(1);
        let x = BAR_X + 292.0;
        assert!(bench.frame((x, BAR_BOTTOM - 17.0), HOVER).1);
        assert!(!bench.frame((x, BAR_BOTTOM - 34.0 - 3.0), HOVER).1);
        assert!(!bench.frame((x, BAR_BOTTOM + 3.0), HOVER).1);
    }

    #[test]
    fn the_bar_is_the_hovered_window_over_one_underneath() {
        const UNDER: WidgetId = WidgetId(1);
        let mut bench = Bench::new(1);
        let (x, y) = (BAR_X + 292.0, BAR_BOTTOM - 17.0);
        let mut hovered = None;
        for _ in 0..2 {
            let mut ctx = UiContext::new(800.0, 600.0);
            ctx.mouse_x = x;
            ctx.mouse_y = y;
            let mut ui = test_frame(&mut ctx, &mut bench.state);
            let z_order = ui.get_z_order();
            ui.compute_hovered_window(&z_order);
            hovered = ui.hovered_window();
            ui.window_fixed(UNDER, 800.0, 600.0, 0.0, 0.0);
            bench.bar.build(
                &mut ui,
                &mut crate::BuildCtx::test(&mut bench.character, &DataTable::default()),
            );
        }
        assert_eq!(hovered, Some(HOTKEY_BAR_WINDOW_ID));
    }

    #[test]
    fn dragging_the_handle_up_adds_rows_up_to_the_maximum() {
        let mut bench = Bench::new(1);
        bench.drag_handle_by(-ROW_H);
        assert_eq!(bench.rows(), 2);

        let mut bench = Bench::new(1);
        bench.drag_handle_by(-10.0 * ROW_H);
        assert_eq!(bench.rows(), HOTKEY_ROWS as u8);
    }

    #[test]
    fn dragging_the_handle_down_removes_rows_but_keeps_one() {
        let mut bench = Bench::new(3);
        bench.drag_handle_by(ROW_H);
        assert_eq!(bench.rows(), 2);

        let mut bench = Bench::new(1);
        bench.drag_handle_by(ROW_H);
        assert_eq!(bench.rows(), 1);
    }

    #[test]
    fn the_close_button_at_the_bottom_right_hides_the_bar() {
        let mut bench = Bench::new(2);
        bench.frame((BAR_X + 308.0 - 8.0, BAR_BOTTOM - 8.0), PRESS);
        assert_eq!(bench.rows(), 0);
    }

    #[test]
    fn the_resize_handle_and_close_button_do_not_overlap_on_one_row() {
        let bar = bar_rect(800.0, 600.0, 1);
        let handle = resize_handle_rect(bar);
        let close = close_button_rect(bar, CLOSE_SIZE);

        assert_eq!((handle.y, handle.x + handle.w), (bar.y, bar.x + bar.w));
        assert_eq!(close.y + close.h, bar.y + bar.h - SLOT_MARGIN);
        assert!(handle.y + handle.h <= close.y);
    }

    #[test]
    fn the_pinned_skill_popup_stays_on_screen_and_off_the_slots() {
        let mut bench = Bench::new(1);
        learn(&mut bench.character, SkillEnum::MgFirebolt, 5, 12);
        bench.character.hotkeys.set_slot(
            0,
            HotkeySlotContent::Skill {
                skill: SkillEnum::MgFirebolt,
                level: 0,
            },
        );
        bench
            .character
            .hotkeys
            .set_slot(1, HotkeySlotContent::Item { item_id: 502 });
        bench.frame(slot_center(0, 0), RIGHT_CLICK);

        let mut ctx = UiContext::new(800.0, 600.0);
        let mut ui = test_frame(&mut ctx, &mut bench.state);
        bench.bar.build(
            &mut ui,
            &mut crate::BuildCtx::test(&mut bench.character, &DataTable::default()),
        );
        let lowest = ui
            .draw_calls
            .iter()
            .flat_map(|call| &call.vertices)
            .map(|v| v.position[1])
            .fold(0.0f32, f32::max);
        assert!(lowest <= 600.0, "drawn down to y = {lowest}");

        // The popup is a popup layer: a slot it covered would ignore the click.
        assert_eq!(bench.item_at(slot_center(0, 1)), Some(2));
    }

    // RO QA adversarial tests (PL-33, PR #20).

    /// One continuous drag, several frames: the handle moves up as rows are
    /// added, so the drag must follow the pointer, not the handle rect.
    #[test]
    fn one_slow_drag_follows_the_pointer_up_and_back_down() {
        let mut bench = Bench::new(1);
        let handle = (BAR_X + 308.0 - 6.0, BAR_BOTTOM - 34.0 + 6.0);
        bench.frame(handle, PRESS);

        bench.frame((handle.0, handle.1 - 0.4 * ROW_H), HOLD);
        assert_eq!(bench.rows(), 1, "less than half a row does not add one");
        bench.frame((handle.0, handle.1 - 0.6 * ROW_H), HOLD);
        assert_eq!(bench.rows(), 2);
        bench.frame((handle.0, handle.1 - 2.0 * ROW_H), HOLD);
        assert_eq!(bench.rows(), 3);
        bench.frame((handle.0, handle.1 + 5.0 * ROW_H), HOLD);
        assert_eq!(bench.rows(), 1, "back below the start clamps to one row");
        bench.frame((handle.0, handle.1 - 1.0 * ROW_H), HOLD);
        assert_eq!(bench.rows(), 2);

        // Released: moving the pointer no longer resizes.
        bench.frame((handle.0, handle.1 - 1.0 * ROW_H), HOVER);
        bench.frame((handle.0, handle.1 - 3.0 * ROW_H), HOVER);
        assert_eq!(bench.rows(), 2);
    }

    /// The pinned popup is still shown after it moved above the bar, and its
    /// close button moved with it.
    #[test]
    fn the_moved_skill_popup_is_drawn_above_the_bar_and_closes_from_there() {
        let mut bench = Bench::new(1);
        learn(&mut bench.character, SkillEnum::MgFirebolt, 5, 12);
        bench.character.hotkeys.set_slot(
            0,
            HotkeySlotContent::Skill {
                skill: SkillEnum::MgFirebolt,
                level: 0,
            },
        );
        bench.frame(slot_center(0, 0), RIGHT_CLICK);
        assert!(bench.bar.described_skill.is_some());

        let bar_top = BAR_BOTTOM - ROW_H;
        let mut ctx = UiContext::new(800.0, 600.0);
        let mut ui = test_frame(&mut ctx, &mut bench.state);
        bench.bar.build(
            &mut ui,
            &mut crate::BuildCtx::test(&mut bench.character, &DataTable::default()),
        );
        let above: Vec<[f32; 2]> = ui
            .draw_calls
            .iter()
            .flat_map(|call| &call.vertices)
            .map(|v| [v.position[0], v.position[1]])
            .filter(|p| p[1] < bar_top)
            .collect();
        assert!(!above.is_empty(), "nothing is drawn above the bar");
        let top = above.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let right = above.iter().map(|p| p[0]).fold(0.0f32, f32::max);
        assert!(top >= 0.0, "popup top at {top}");
        drop(ui);

        // Just above slot 0 the popup takes the pointer; the world does not get it.
        assert!(bench.frame((slot_center(0, 0).0, bar_top - 3.0), HOVER).1);

        // Its close button sits in its new top-right corner.
        bench.frame((right - 3.0 - 6.0, top + 3.0 + 6.0), PRESS);
        assert!(bench.bar.described_skill.is_none());
    }

    #[test]
    fn the_skill_popup_opens_above_the_bar_even_when_it_would_fit_below() {
        let mut bench = Bench::on_screen(4, (1024.0, 768.0));
        bench
            .character
            .hotkeys
            .set_slot(HOTKEY_COLS * 2, HotkeySlotContent::Item { item_id: 502 });
        bench.pin_skill_on(HOTKEY_COLS * 3);
        let bar = bar_rect(1024.0, 768.0, 4);

        let (_, bottom) = bench.popup_extent();
        assert!(bottom <= bar.y, "popup bottom {bottom}, bar top {}", bar.y);

        // Slot 18, right under the pinned slot, takes the click again.
        let under = (bar.x + 24.0, row_y(bar, 2) + 5.0 + 14.0);
        assert_eq!(bench.item_at(under), Some(2));
    }

    #[test]
    fn a_skill_popup_taller_than_the_room_above_the_bar_stops_at_the_screen_top() {
        let mut bench = Bench::on_screen(4, (800.0, 170.0));
        bench.pin_skill_on(HOTKEY_COLS * 3);
        let bar = bar_rect(800.0, 170.0, 4);

        let (top, bottom) = bench.popup_extent();
        assert!(bottom - top > bar.y, "the popup must not fit above the bar");
        assert_eq!(top, 0.0);
    }

    // RO QA adversarial tests (PL-39, PR #21).

    /// The popup is a popup layer, so a slot it still covered would swallow
    /// the click. Every slot of the column under a top-row popup must answer,
    /// not only the one right below it.
    #[test]
    fn qa_every_row_under_a_top_row_popup_takes_clicks_on_a_tall_screen() {
        let mut bench = Bench::on_screen(4, (1024.0, 768.0));
        for row in 0..3 {
            bench
                .character
                .hotkeys
                .set_slot(HOTKEY_COLS * row, HotkeySlotContent::Item { item_id: 502 });
        }
        bench.pin_skill_on(HOTKEY_COLS * 3);
        let bar = bar_rect(1024.0, 768.0, 4);

        for row in 0..3 {
            let point = (bar.x + 24.0, row_y(bar, row) + 5.0 + 14.0);
            assert_eq!(bench.item_at(point), Some(2), "row {row}");
        }
        assert!(
            bench.bar.described_skill.is_some(),
            "a slot click unpinned it"
        );
    }

    /// A skill pinned from the bottom row of a 4-row bar opens above the
    /// whole bar, not just above its own row.
    #[test]
    fn qa_a_bottom_row_popup_clears_every_row_of_a_tall_bar() {
        let mut bench = Bench::on_screen(4, (1024.0, 768.0));
        bench
            .character
            .hotkeys
            .set_slot(HOTKEY_COLS * 3, HotkeySlotContent::Item { item_id: 502 });
        bench.pin_skill_on(0);
        let bar = bar_rect(1024.0, 768.0, 4);

        let (top, bottom) = bench.popup_extent();
        assert!(top >= 0.0, "popup top {top}");
        assert!(bottom <= bar.y, "popup bottom {bottom}, bar top {}", bar.y);
        let top_row = (bar.x + 24.0, row_y(bar, 3) + 5.0 + 14.0);
        assert_eq!(bench.item_at(top_row), Some(2));
    }

    /// On a tall screen the popup moves although it fits below; its close
    /// button must move with it, and pressing it unpins the skill.
    #[test]
    fn qa_the_close_button_follows_a_popup_that_fit_below() {
        let mut bench = Bench::on_screen(4, (1024.0, 768.0));
        bench.pin_skill_on(HOTKEY_COLS * 3);
        let bar = bar_rect(1024.0, 768.0, 4);

        let mut ctx = UiContext::new(1024.0, 768.0);
        let mut ui = test_frame(&mut ctx, &mut bench.state);
        bench.bar.build(
            &mut ui,
            &mut crate::BuildCtx::test(&mut bench.character, &DataTable::default()),
        );
        let above: Vec<[f32; 2]> = ui
            .draw_calls
            .iter()
            .flat_map(|call| &call.vertices)
            .map(|v| [v.position[0], v.position[1]])
            .filter(|p| p[1] < bar.y)
            .collect();
        drop(ui);
        assert!(!above.is_empty(), "nothing is drawn above the bar");
        let top = above.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let right = above.iter().map(|p| p[0]).fold(0.0f32, f32::max);

        bench.frame((right - 3.0 - 6.0, top + 3.0 + 6.0), PRESS);
        assert!(bench.bar.described_skill.is_none());
    }

    /// A screen shorter than the bar puts the bar's top above y = 0. The
    /// popup is clamped to the screen top instead of going negative.
    #[test]
    fn qa_a_bar_taller_than_the_screen_keeps_the_popup_at_the_top() {
        let mut bench = Bench::on_screen(4, (800.0, 100.0));
        bench.pin_skill_on(HOTKEY_COLS * 3);
        assert!(bar_rect(800.0, 100.0, 4).y < 0.0);

        let (top, _) = bench.popup_extent();
        assert_eq!(top, 0.0);
    }

    /// `HUD_BOTTOM_RESERVED` is a plain number in the HUD helper. If the bar's
    /// margin or row height grows, the chat default must not slide under it.
    #[test]
    fn qa_the_reserved_bottom_strip_covers_a_one_row_bar() {
        use crate::helper::jx1_hud::HUD_BOTTOM_RESERVED;
        assert!(HUD_BOTTOM_RESERVED >= BOTTOM_MARGIN + ROW_H);
        for (w, h) in [(800.0, 600.0), (1024.0, 768.0), (1920.0, 1080.0)] {
            assert!(bar_rect(w, h, 1).y >= h - HUD_BOTTOM_RESERVED, "{w}x{h}");
        }
    }

    #[test]
    fn the_bar_is_centered_and_above_the_exp_bar_on_any_screen_and_row_count() {
        for (w, h) in [
            (800.0, 600.0),
            (1024.0, 768.0),
            (1025.0, 769.0),
            (1920.0, 1080.0),
        ] {
            for rows in 1..=HOTKEY_ROWS {
                let bar = bar_rect(w, h, rows);
                assert!(
                    (bar.x - (w - (bar.x + bar.w))).abs() <= 1.0,
                    "{w}x{h} {rows}"
                );
                assert_eq!(bar.y + bar.h, h - 14.0, "{w}x{h} {rows}");
                assert_eq!(bar.h, rows as f32 * ROW_H);
                assert_eq!(row_y(bar, 0), h - 14.0 - ROW_H, "F1-F9 stay put");
                assert_eq!(row_y(bar, rows - 1), bar.y, "the last row is on top");
            }
        }
    }
}
