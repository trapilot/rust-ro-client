use crate::Window;
use crate::helper::window_chrome::{
    FOOTER_TEX, SYS_BASE_OFF_TEX, SYS_BASE_ON_TEX, TITLEBAR_TEX, draw_container, draw_footer,
    draw_titlebar, label_color, text_color,
};
use ragnarok_game::event::{CharacterInfo, GameEvent};
use ragnarok_game::job_class::job_class_name;
use ragnarok_ui::draw::{self, DrawCall, TextureRef};
use ragnarok_ui::frame::{ButtonTextures, TextInputBg, UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;
use ragnarok_ui::text_input::TextInput;

const TITLE_BAR_H: f32 = 22.0;

pub const CELL_W: f32 = 104.0;
pub const CELL_H: f32 = 120.0;
const CELL_GAP: f32 = 6.0;
const GRID_TOP: f32 = TITLE_BAR_H + 8.0;
const PANEL_H: f32 = 100.0;
const FOOTER_H: f32 = 28.0;
const MIN_WIN_W: f32 = 576.0;
const SIDE_MARGIN: f32 = 16.0;
const PANEL_GAP: f32 = 8.0;
const SPRITE_BOTTOM_MARGIN: f32 = 14.0;

const ARROW_W: f32 = 13.0;
const ARROW_H: f32 = 13.0;

const BTN_W: f32 = 42.0;
const BTN_H: f32 = 20.0;
const BTN_BOTTOM: f32 = 4.0;
const OK_RIGHT: f32 = 50.0;
const CANCEL_RIGHT: f32 = 4.0;
const DEL_LEFT: f32 = 4.0;

const VAL_COL1_X: f32 = 68.0;
const VAL_COL2_X: f32 = 216.0;
const LABEL_COL1_X: f32 = 16.0;
const LABEL_COL2_X: f32 = 164.0;
const ROW_YS: [f32; 6] = [2.0, 18.0, 34.0, 50.0, 66.0, 82.0];
const LEFT_LABELS: [&str; 6] = ["Name", "Job", "Lv", "Exp", "HP", "SP"];
const RIGHT_LABELS: [&str; 6] = ["STR", "AGI", "VIT", "INT", "DEX", "LUK"];

pub const CHAR_SELECT_WINDOW_ID: WidgetId = WidgetId(210);
const OK_ID: WidgetId = WidgetId(200);
const CANCEL_ID: WidgetId = WidgetId(201);
const MAKE_ID: WidgetId = WidgetId(202);
const DEL_ID: WidgetId = WidgetId(203);
const ARROW_L_ID: WidgetId = WidgetId(204);
const ARROW_R_ID: WidgetId = WidgetId(205);
const DEL_CONFIRM_ID: WidgetId = WidgetId(206);
const DEL_CANCEL_ID: WidgetId = WidgetId(207);
const DEL_INPUT_ID: WidgetId = WidgetId(208);
const UNDO_ID: WidgetId = WidgetId(209);
/// Cell `i` of the page is `CELL_ID_BASE + i`; 8x8 at most, so 220..=283.
const CELL_ID_BASE: u32 = CHAR_SELECT_WINDOW_ID.0 + 10;

const DIALOG_W: f32 = 300.0;
const DIALOG_H: f32 = 140.0;
const DIALOG_TITLE_H: f32 = 17.0;
const DIALOG_FOOTER_H: f32 = 30.0;
const PASSWORD_MAX_LEN: usize = 23;

const BOX_TEXTURE: &str = ragnarok_resources::ui::login::BOX_SELECT;
const ARROW_L_TEXTURE: &str = ragnarok_resources::ui::SCROLL1LEFT;
const ARROW_R_TEXTURE: &str = ragnarok_resources::ui::SCROLL1RIGHT;

const OK_BTN: ButtonTextures = ButtonTextures {
    normal: ragnarok_resources::ui::BTN_OK,
    hover: ragnarok_resources::ui::BTN_OK_A,
    pressed: ragnarok_resources::ui::BTN_OK_B,
};
const CANCEL_BTN: ButtonTextures = ButtonTextures {
    normal: ragnarok_resources::ui::BTN_CANCEL,
    hover: ragnarok_resources::ui::BTN_CANCEL_A,
    pressed: ragnarok_resources::ui::BTN_CANCEL_B,
};
const MAKE_BTN: ButtonTextures = ButtonTextures {
    normal: ragnarok_resources::ui::BTN_MAKE,
    hover: ragnarok_resources::ui::BTN_MAKE_A,
    pressed: ragnarok_resources::ui::BTN_MAKE_B,
};
const DEL_BTN: ButtonTextures = ButtonTextures {
    normal: ragnarok_resources::ui::BTN_DEL,
    hover: ragnarok_resources::ui::BTN_DEL_A,
    pressed: ragnarok_resources::ui::BTN_DEL_B,
};
const ARROW_L_BTN: ButtonTextures = ButtonTextures {
    normal: ARROW_L_TEXTURE,
    hover: ARROW_L_TEXTURE,
    pressed: ARROW_L_TEXTURE,
};
const ARROW_R_BTN: ButtonTextures = ButtonTextures {
    normal: ARROW_R_TEXTURE,
    hover: ARROW_R_TEXTURE,
    pressed: ARROW_R_TEXTURE,
};

const TEXT_COLOR: [f32; 4] = [0.15, 0.16, 0.32, 1.0];
const FALLBACK_TEXT_COLOR: [f32; 4] = [0.9, 0.9, 0.95, 1.0];
const CELL_BORDER_COLOR: [f32; 4] = [0.78, 0.80, 0.86, 1.0];
const CELL_SELECTED_COLOR: [f32; 4] = [0.5, 0.62, 0.9, 1.0];
const DISABLED_CELL_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 0.5];
const LOCK_OVERLAY_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 0.45];
const LOCK_COLOR: [f32; 4] = [0.95, 0.8, 0.2, 1.0];
const DELETING_COLOR: [f32; 4] = [0.9, 0.2, 0.2, 1.0];

/// One occupied, on-screen cell the client uses to place the animated sprite.
pub struct CharSlotView {
    pub char_index: usize,
    pub anchor: [f32; 2],
    pub selected: bool,
    pub locked: bool,
}

/// Window-relative geometry of the character grid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridLayout {
    pub cols: usize,
    pub win_w: f32,
    pub win_h: f32,
    pub grid_x: f32,
    pub grid_h: f32,
}

impl GridLayout {
    /// Top-left of the cell at `index_in_page`.
    pub fn cell_pos(&self, index_in_page: usize) -> (f32, f32) {
        let col = index_in_page % self.cols;
        let row = index_in_page / self.cols;
        (
            self.grid_x + col as f32 * (CELL_W + CELL_GAP),
            GRID_TOP + row as f32 * (CELL_H + CELL_GAP),
        )
    }

    fn panel_y(&self) -> f32 {
        GRID_TOP + self.grid_h + PANEL_GAP
    }
}

pub fn grid_layout(cols: usize, rows: usize) -> GridLayout {
    let cols = cols.max(1);
    let rows = rows.max(1);
    let grid_w = cols as f32 * CELL_W + (cols - 1) as f32 * CELL_GAP;
    let grid_h = rows as f32 * CELL_H + (rows - 1) as f32 * CELL_GAP;
    let win_w = (grid_w + 2.0 * SIDE_MARGIN).max(MIN_WIN_W);
    GridLayout {
        cols,
        win_w,
        win_h: GRID_TOP + grid_h + PANEL_GAP + PANEL_H + FOOTER_H,
        grid_x: (win_w - grid_w) / 2.0,
        grid_h,
    }
}

/// Time left before a character queued for deletion disappears.
pub fn format_delete_remaining(delete_date: u32, now_unix: u64) -> String {
    if delete_date == 0 {
        return String::new();
    }
    let remaining = delete_date as i64 - now_unix as i64;
    if remaining <= 0 {
        "Deleting".to_string()
    } else if remaining < 60 {
        "<1m".to_string()
    } else if remaining < 3600 {
        format!("{}m", remaining / 60)
    } else {
        format!("{}h {}m", remaining / 3600, remaining % 3600 / 60)
    }
}

/// Open only while a character is awaiting the account password confirmation
/// of its deletion.
struct DeleteDialog {
    gid: u32,
    password: TextInput,
    error: Option<String>,
}

pub struct CharSelectWindow {
    pub characters: Vec<CharacterInfo>,
    cols: usize,
    rows: usize,
    total_slots: usize,
    page: usize,
    selected: usize,
    now_unix: u64,
    pub has_grf_textures: bool,
    win_origin: (f32, f32),
    delete_dialog: Option<DeleteDialog>,
    delete_status: Option<String>,
    /// Set from the Undo click until the server answers, so a double click sends
    /// one request.
    cancel_in_flight: Option<u32>,
    sprite_insert_index: Option<usize>,
}

impl CharSelectWindow {
    /// `total_slots == 0` means the server did not say: one page is shown.
    pub fn new(
        characters: Vec<CharacterInfo>,
        total_slots: usize,
        cols: usize,
        rows: usize,
    ) -> Self {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let total_slots = if total_slots == 0 {
            cols * rows
        } else {
            total_slots
        };
        Self {
            characters,
            cols,
            rows,
            total_slots,
            page: 0,
            selected: 0,
            now_unix: 0,
            has_grf_textures: false,
            win_origin: (0.0, 0.0),
            delete_dialog: None,
            delete_status: None,
            cancel_in_flight: None,
            sprite_insert_index: None,
        }
    }

    pub fn layout(&self) -> GridLayout {
        grid_layout(self.cols, self.rows)
    }

    pub fn total_slots(&self) -> usize {
        self.total_slots
    }

    fn page_size(&self) -> usize {
        self.cols * self.rows
    }

    fn pages(&self) -> usize {
        self.total_slots.div_ceil(self.page_size()).max(1)
    }

    pub fn sprite_insert_index(&self) -> Option<usize> {
        self.sprite_insert_index
    }

    /// The clock is injected so the window never reads it.
    pub fn set_now_unix(&mut self, now_unix: u64) {
        self.now_unix = now_unix;
    }

    pub fn select(&mut self, slot: usize) {
        if slot < self.total_slots {
            self.selected = slot;
            self.page = slot / self.page_size();
        }
    }

    /// Restore the previously selected slot (from persisted config), placing the
    /// cursor on its page. Ignored if the slot is out of range.
    pub fn preselect_slot(&mut self, slot: Option<u8>) {
        if let Some(slot) = slot {
            // Slots are list indices, so only indices backed by a character are
            // worth restoring (a short list must not land the cursor on a blank cell).
            let slot = slot as usize;
            if slot < self.characters.len() {
                self.select(slot);
            }
        }
    }

    pub fn open_delete_dialog(&mut self, gid: u32, _delete_reserved_date: i32) {
        // Idempotent: a late server answer must not reset the password field the
        // user is typing in.
        if self.delete_dialog.as_ref().map(|d| d.gid) == Some(gid) {
            return;
        }
        self.delete_status = None;
        self.delete_dialog = Some(DeleteDialog {
            gid,
            password: TextInput::new(PASSWORD_MAX_LEN, true),
            error: None,
        });
    }

    pub fn close_delete_dialog(&mut self) {
        self.delete_dialog = None;
    }

    pub fn set_delete_dialog_error(&mut self, msg: String) {
        if let Some(dialog) = &mut self.delete_dialog {
            dialog.error = Some(msg);
        }
    }

    pub fn set_delete_status(&mut self, msg: String) {
        self.delete_status = Some(msg);
    }

    /// The character stays on the grid, locked, until the server stops listing it.
    pub fn mark_pending_deletion(&mut self, gid: u32, delete_date: i32) {
        let Some(character) = self.characters.iter_mut().find(|c| c.gid == gid) else {
            return;
        };
        character.delete_date = delete_date.max(0) as u32;
        self.delete_dialog = None;
    }

    pub fn apply_cancel_deletion_result(&mut self, gid: u32, success: bool) {
        if self.cancel_in_flight == Some(gid) {
            self.cancel_in_flight = None;
        }
        if success {
            let Some(character) = self.characters.iter_mut().find(|c| c.gid == gid) else {
                return;
            };
            character.delete_date = 0;
            self.delete_status = Some("Deletion cancelled.".to_string());
        } else {
            self.delete_status = Some("Failed to cancel deletion.".to_string());
        }
    }

    pub fn remove_character(&mut self, gid: u32) {
        self.characters.retain(|c| c.gid != gid);
    }

    fn selected_slot(&self) -> usize {
        self.selected
    }

    /// Characters are laid out in list order (not by their stored `char_num`), so
    /// slots left behind by deleted characters never leave gaps on screen.
    fn character_at(&self, slot: usize) -> Option<&CharacterInfo> {
        self.characters.get(slot)
    }

    fn is_locked(&self, slot: usize) -> bool {
        self.character_at(slot)
            .is_some_and(CharacterInfo::is_pending_deletion)
    }

    /// Left and right wrap around all slots.
    fn move_selection(&mut self, delta: i32) {
        let count = self.total_slots as i32;
        let next = (self.selected as i32 + delta).rem_euclid(count) as usize;
        self.select(next);
    }

    /// Up and down stay put at the first and last row.
    fn move_vertical(&mut self, delta: i32) {
        let next = self.selected as i32 + delta;
        if (0..self.total_slots as i32).contains(&next) {
            self.select(next as usize);
        }
    }

    fn change_page(&mut self, delta: i32) {
        let pages = self.pages() as i32;
        let page = (self.page as i32 + delta).rem_euclid(pages) as usize;
        let slot = page * self.page_size() + self.selected % self.page_size();
        self.select(slot.min(self.total_slots - 1));
    }

    /// Occupied cells on the current page, in screen space, for the sprite pass.
    pub fn visible_slot_views(&self) -> Vec<CharSlotView> {
        let layout = self.layout();
        let mut out = Vec::new();
        for in_page in 0..self.page_size() {
            let slot = self.page * self.page_size() + in_page;
            if slot >= self.total_slots || slot >= self.characters.len() {
                continue;
            }
            let (x, y) = layout.cell_pos(in_page);
            out.push(CharSlotView {
                char_index: slot,
                anchor: [
                    self.win_origin.0 + x + CELL_W / 2.0,
                    self.win_origin.1 + y + CELL_H - SPRITE_BOTTOM_MARGIN,
                ],
                selected: slot == self.selected,
                locked: self.is_locked(slot),
            });
        }
        out
    }

    pub fn build(&mut self, ui: &mut UiFrame) -> Vec<GameEvent> {
        let mut events = Vec::new();
        self.sprite_insert_index = None;
        let modal = self.delete_dialog.is_some();

        if !modal {
            if ui.ctx.key_left {
                self.move_selection(-1);
            }
            if ui.ctx.key_right {
                self.move_selection(1);
            }
            if ui.ctx.key_up {
                self.move_vertical(-(self.cols as i32));
            }
            if ui.ctx.key_down {
                self.move_vertical(self.cols as i32);
            }
        }

        let prev_grf = ui.has_grf_textures;
        ui.has_grf_textures = self.has_grf_textures;
        self.build_frame(ui, &mut events);
        ui.has_grf_textures = prev_grf;

        self.sprite_insert_index = Some(ui.draw_calls.len());
        self.build_lock_overlays(ui);

        if modal {
            self.build_delete_dialog(ui, &mut events);
            return events;
        }

        let slot = self.selected_slot();
        if ui.ctx.key_enter {
            if let Some(event) = self.activate(slot) {
                events.push(event);
            }
        }
        if ui.ctx.key_escape {
            events.push(GameEvent::BackToLogin);
        }

        events
    }

    /// Enter or double-click on `slot`: enter the game, or create a character on
    /// an empty cell. Locked characters and cells past the slot count do nothing.
    fn activate(&self, slot: usize) -> Option<GameEvent> {
        if slot >= self.total_slots || self.is_locked(slot) {
            return None;
        }
        Some(if self.character_at(slot).is_some() {
            GameEvent::RequestSelectCharacter { slot: slot as u8 }
        } else {
            GameEvent::RequestCreateCharacter { slot: slot as u8 }
        })
    }

    fn build_frame(&mut self, ui: &mut UiFrame, events: &mut Vec<GameEvent>) {
        let layout = self.layout();
        let grf = self.has_grf_textures;
        let win = ui.window_account(
            CHAR_SELECT_WINDOW_ID,
            layout.win_w,
            layout.win_h,
            TITLE_BAR_H,
        );
        self.win_origin = (win.x, win.y);

        if grf {
            draw_titlebar(ui, win.x, win.y, layout.win_w, TITLE_BAR_H, true);
            let body_h = layout.win_h - TITLE_BAR_H - FOOTER_H;
            draw_container(ui, win.x, win.y + TITLE_BAR_H, layout.win_w, body_h, true);
            draw_footer(
                ui,
                win.x,
                win.y + layout.win_h - FOOTER_H,
                layout.win_w,
                FOOTER_H,
                true,
            );
        } else {
            push_color_quad(
                ui,
                win.x,
                win.y,
                layout.win_w,
                layout.win_h,
                [0.08, 0.08, 0.12, 0.95],
            );
            let title = "Character Select";
            let tw = ui.atlas.measure_text(title);
            ui.text(
                win.x + (layout.win_w - tw) / 2.0,
                win.y + ui.atlas.line_height,
                title,
                [1.0, 1.0, 1.0, 1.0],
            );
        }

        self.build_cells(ui, win.x, win.y, events);
        self.build_arrows(ui, win.x, win.y);
        self.build_info_panel(ui, win.x, win.y);
        self.build_buttons(ui, win.x, win.y, events);
    }

    fn build_cells(&mut self, ui: &mut UiFrame, ox: f32, oy: f32, events: &mut Vec<GameEvent>) {
        let layout = self.layout();
        let grf = self.has_grf_textures;
        let name_color = if grf { TEXT_COLOR } else { FALLBACK_TEXT_COLOR };
        for in_page in 0..self.page_size() {
            let slot = self.page * self.page_size() + in_page;
            let (x, y) = layout.cell_pos(in_page);
            let rect = Rect::new(ox + x, oy + y, CELL_W, CELL_H);

            if slot >= self.total_slots {
                push_color_quad(ui, rect.x, rect.y, rect.w, rect.h, DISABLED_CELL_COLOR);
                continue;
            }

            if !grf {
                push_border(ui, rect, CELL_BORDER_COLOR);
            }
            let resp = ui.interact(WidgetId(CELL_ID_BASE + in_page as u32), rect);
            if resp.hovered() {
                ui.any_interactive_hovered = true;
            }
            if self.delete_dialog.is_none() {
                if resp.clicked() {
                    self.selected = slot;
                }
                if resp.double_clicked() {
                    self.selected = slot;
                    if let Some(event) = self.activate(slot) {
                        events.push(event);
                    }
                }
            }

            if slot == self.selected {
                if grf {
                    push_quad(
                        ui,
                        rect.x - 5.0,
                        rect.y - 4.0,
                        CELL_W + 10.0,
                        CELL_H + 8.0,
                        TextureRef::Named(BOX_TEXTURE.to_string()),
                    );
                } else {
                    push_border(ui, rect, CELL_SELECTED_COLOR);
                }
            }

            if let Some(ch) = self.character_at(slot) {
                let name = fit_text(ui, &ch.name, CELL_W - 6.0);
                let nw = ui.atlas.measure_text(&name);
                ui.text(
                    rect.x + (CELL_W - nw) / 2.0,
                    rect.y + CELL_H - 2.0,
                    &name,
                    name_color,
                );
            }
        }
    }

    fn build_lock_overlays(&mut self, ui: &mut UiFrame) {
        let layout = self.layout();
        let (ox, oy) = self.win_origin;
        let views = self.visible_slot_views();
        for view in views.into_iter().filter(|v| v.locked) {
            let in_page = view.char_index % self.page_size();
            let (x, y) = layout.cell_pos(in_page);
            let (cx, cy) = (ox + x, oy + y);
            push_color_quad(ui, cx, cy, CELL_W, CELL_H, LOCK_OVERLAY_COLOR);

            let lock_x = cx + CELL_W - 14.0 - 6.0;
            let lock_y = cy + 6.0;
            push_color_quad(ui, lock_x + 3.0, lock_y, 8.0, 2.0, LOCK_COLOR);
            push_color_quad(ui, lock_x + 3.0, lock_y, 2.0, 6.0, LOCK_COLOR);
            push_color_quad(ui, lock_x + 9.0, lock_y, 2.0, 6.0, LOCK_COLOR);
            push_color_quad(ui, lock_x, lock_y + 6.0, 14.0, 10.0, LOCK_COLOR);

            let lh = ui.atlas.line_height;
            let remaining = self
                .character_at(view.char_index)
                .map(|c| format_delete_remaining(c.delete_date, self.now_unix))
                .unwrap_or_default();
            ui.text(cx + 6.0, cy + CELL_H / 2.0, "Deleting", DELETING_COLOR);
            if !remaining.is_empty() && remaining != "Deleting" {
                ui.text(cx + 6.0, cy + CELL_H / 2.0 + lh, &remaining, DELETING_COLOR);
            }
        }
    }

    fn build_arrows(&mut self, ui: &mut UiFrame, ox: f32, oy: f32) {
        if self.pages() <= 1 || self.delete_dialog.is_some() {
            return;
        }
        let layout = self.layout();
        let y = oy + GRID_TOP + layout.grid_h / 2.0 - ARROW_H / 2.0;
        let left = Rect::new(ox + (layout.grid_x - ARROW_W) / 2.0, y, ARROW_W, ARROW_H);
        let right = Rect::new(
            ox + layout.win_w - (layout.grid_x + ARROW_W) / 2.0,
            y,
            ARROW_W,
            ARROW_H,
        );
        if ui.button(ARROW_L_ID, left, &ARROW_L_BTN, "<").clicked() {
            self.change_page(-1);
        }
        if ui.button(ARROW_R_ID, right, &ARROW_R_BTN, ">").clicked() {
            self.change_page(1);
        }
        let label = format!("{}/{}", self.page + 1, self.pages());
        let lw = ui.atlas.measure_text(&label);
        let ty = oy + layout.win_h - BTN_BOTTOM - BTN_H
            + (BTN_H - ui.atlas.line_height) / 2.0
            + ui.atlas.line_height;
        let color = if self.has_grf_textures {
            TEXT_COLOR
        } else {
            FALLBACK_TEXT_COLOR
        };
        ui.text(ox + (layout.win_w - lw) / 2.0, ty, &label, color);
    }

    fn build_info_panel(&mut self, ui: &mut UiFrame, ox: f32, oy: f32) {
        let Some(ch) = self.character_at(self.selected_slot()) else {
            return;
        };
        let layout = self.layout();
        let left_edge = ox + (layout.win_w - MIN_WIN_W) / 2.0;
        let panel_y = oy + layout.panel_y();
        let grf = self.has_grf_textures;
        let value_color = if grf { TEXT_COLOR } else { FALLBACK_TEXT_COLOR };
        let label_color = label_color(grf);
        let left = [
            ch.name.clone(),
            job_class_name(ch.class),
            ch.base_level.to_string(),
            ch.base_exp.to_string(),
            format!("{} / {}", ch.hp, ch.max_hp),
            format!("{} / {}", ch.sp, ch.max_sp),
        ];
        let right = [
            ch.str.to_string(),
            ch.agi.to_string(),
            ch.vit.to_string(),
            ch.int.to_string(),
            ch.dex.to_string(),
            ch.luk.to_string(),
        ];
        for (i, y) in ROW_YS.iter().enumerate() {
            let ty = panel_y + y + ui.atlas.line_height / 1.5;
            ui.text(left_edge + LABEL_COL1_X, ty, LEFT_LABELS[i], label_color);
            ui.text(left_edge + VAL_COL1_X, ty, &left[i], value_color);
            ui.text(left_edge + LABEL_COL2_X, ty, RIGHT_LABELS[i], label_color);
            ui.text(left_edge + VAL_COL2_X, ty, &right[i], value_color);
        }
    }

    fn build_buttons(&mut self, ui: &mut UiFrame, ox: f32, oy: f32, events: &mut Vec<GameEvent>) {
        let layout = self.layout();
        let btn_y = oy + layout.win_h - BTN_BOTTOM - BTN_H;
        let modal = self.delete_dialog.is_some();
        let slot = self.selected_slot();
        let selected = self.character_at(slot);
        let locked = selected.is_some_and(CharacterInfo::is_pending_deletion);
        let occupied = selected.is_some();
        let selected_gid = selected.map(|c| c.gid);
        let undo_gid = selected
            .filter(|c| locked && u64::from(c.delete_date) > self.now_unix)
            .map(|c| c.gid);

        let cancel = Rect::new(
            ox + layout.win_w - CANCEL_RIGHT - BTN_W,
            btn_y,
            BTN_W,
            BTN_H,
        );
        if ui
            .button(CANCEL_ID, cancel, &CANCEL_BTN, "Cancel")
            .clicked()
            && !modal
        {
            events.push(GameEvent::BackToLogin);
        }

        let action = Rect::new(ox + layout.win_w - OK_RIGHT - BTN_W, btn_y, BTN_W, BTN_H);
        if occupied && !locked {
            if ui.button(OK_ID, action, &OK_BTN, "OK").clicked() && !modal {
                events.push(GameEvent::RequestSelectCharacter { slot: slot as u8 });
            }
            let del = Rect::new(ox + DEL_LEFT, btn_y, BTN_W, BTN_H);
            if ui.button(DEL_ID, del, &DEL_BTN, "del").clicked() && !modal {
                if let Some(gid) = selected_gid {
                    self.open_delete_dialog(gid, 0);
                }
            }
        } else if let Some(gid) = undo_gid {
            let clicked = ui.button(UNDO_ID, action, &OK_BTN, "Undo").clicked();
            if clicked && !modal && self.cancel_in_flight.is_none() {
                self.cancel_in_flight = Some(gid);
                events.push(GameEvent::RequestDeleteCharacterCancel { gid });
            }
        } else if !occupied
            && slot < self.total_slots
            && ui.button(MAKE_ID, action, &MAKE_BTN, "Make").clicked()
            && !modal
        {
            events.push(GameEvent::RequestCreateCharacter { slot: slot as u8 });
        }

        if let Some(msg) = &self.delete_status {
            ui.text(
                ox + DEL_LEFT,
                btn_y - ui.atlas.line_height,
                msg,
                [0.85, 0.3, 0.3, 1.0],
            );
        }
    }

    fn build_delete_dialog(&mut self, ui: &mut UiFrame, events: &mut Vec<GameEvent>) {
        let (ox, oy) = self.win_origin;
        let layout = self.layout();
        let dx = ox + (layout.win_w - DIALOG_W) / 2.0;
        let dy = oy + (layout.win_h - DIALOG_H) / 2.0;
        let grf = self.has_grf_textures;
        let fg = text_color(grf);

        push_color_quad(
            ui,
            ox,
            oy,
            layout.win_w,
            layout.win_h,
            [0.0, 0.0, 0.0, 0.55],
        );

        draw_titlebar(ui, dx, dy, DIALOG_W, DIALOG_TITLE_H, grf);
        let body_y = dy + DIALOG_TITLE_H;
        let body_h = DIALOG_H - DIALOG_TITLE_H - DIALOG_FOOTER_H;
        draw_container(ui, dx, body_y, DIALOG_W, body_h, grf);
        let footer_y = dy + DIALOG_H - DIALOG_FOOTER_H;
        draw_footer(ui, dx, footer_y, DIALOG_W, DIALOG_FOOTER_H, grf);

        let lh = ui.atlas.line_height;
        let name = self
            .delete_dialog
            .as_ref()
            .and_then(|d| self.characters.iter().find(|c| c.gid == d.gid))
            .map(|c| c.name.clone())
            .unwrap_or_default();
        ui.text(
            dx + 20.0,
            dy + DIALOG_TITLE_H - 4.0,
            &format!("Delete {name}?"),
            fg,
        );
        ui.text(
            dx + 12.0,
            body_y + lh,
            "Enter your password to confirm:",
            fg,
        );

        let dialog = self.delete_dialog.as_mut().unwrap();
        let input_rect = Rect::new(dx + 12.0, body_y + lh * 1.6, DIALOG_W - 24.0, 18.0);
        ui.text_input(
            DEL_INPUT_ID,
            input_rect,
            &mut dialog.password,
            TextInputBg::Default,
        );

        if let Some(err) = &dialog.error {
            ui.text(dx + 12.0, body_y + lh * 3.0, err, [0.85, 0.3, 0.3, 1.0]);
        }

        let gid = dialog.gid;
        let password = dialog.password.text.clone();
        let btn_y = footer_y + (DIALOG_FOOTER_H - BTN_H) / 2.0;
        let confirm = Rect::new(dx + DIALOG_W - OK_RIGHT - BTN_W, btn_y, BTN_W, BTN_H);
        let cancel = Rect::new(dx + DIALOG_W - CANCEL_RIGHT - BTN_W, btn_y, BTN_W, BTN_H);

        let submit =
            ui.button(DEL_CONFIRM_ID, confirm, &OK_BTN, "OK").clicked() || ui.ctx.key_enter;
        if submit {
            events.push(GameEvent::RequestDeleteCharacterConfirm { gid, password });
        }
        if ui
            .button(DEL_CANCEL_ID, cancel, &CANCEL_BTN, "Cancel")
            .clicked()
            || ui.ctx.key_escape
        {
            self.close_delete_dialog();
        }
    }
}

fn push_quad(ui: &mut UiFrame, x: f32, y: f32, w: f32, h: f32, texture: TextureRef) {
    let (v, i) = draw::quad_vertices(x, y, w, h, [1.0, 1.0, 1.0, 1.0]);
    ui.draw_calls.push(DrawCall {
        vertices: v.to_vec(),
        indices: i.to_vec(),
        texture,
    });
}

fn push_color_quad(ui: &mut UiFrame, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
    let (v, i) = draw::quad_vertices(x, y, w, h, color);
    ui.draw_calls.push(DrawCall {
        vertices: v.to_vec(),
        indices: i.to_vec(),
        texture: TextureRef::White,
    });
}

fn push_border(ui: &mut UiFrame, rect: Rect, color: [f32; 4]) {
    let b = 1.0;
    for (bx, by, bw, bh) in [
        (rect.x, rect.y, rect.w, b),
        (rect.x, rect.y + rect.h - b, rect.w, b),
        (rect.x, rect.y, b, rect.h),
        (rect.x + rect.w - b, rect.y, b, rect.h),
    ] {
        push_color_quad(ui, bx, by, bw, bh, color);
    }
}

/// `text` cut with ".." so it fits `max_w` pixels.
fn fit_text(ui: &UiFrame, text: &str, max_w: f32) -> String {
    if ui.atlas.measure_text(text) <= max_w {
        return text.to_string();
    }
    let mut cut: String = text.to_string();
    while !cut.is_empty() {
        cut.pop();
        let candidate = format!("{cut}..");
        if ui.atlas.measure_text(&candidate) <= max_w {
            return candidate;
        }
    }
    String::new()
}

impl Window for CharSelectWindow {
    fn has_grf_textures(&self) -> bool {
        self.has_grf_textures
    }
    fn set_has_grf_textures(&mut self, value: bool) {
        self.has_grf_textures = value;
    }

    fn window_size(&self) -> (f32, f32) {
        let layout = self.layout();
        (layout.win_w, layout.win_h)
    }

    fn grf_texture_paths() -> Vec<&'static str> {
        vec![
            BOX_TEXTURE,
            ARROW_L_TEXTURE,
            ARROW_R_TEXTURE,
            OK_BTN.normal,
            OK_BTN.hover,
            OK_BTN.pressed,
            CANCEL_BTN.normal,
            CANCEL_BTN.hover,
            CANCEL_BTN.pressed,
            MAKE_BTN.normal,
            MAKE_BTN.hover,
            MAKE_BTN.pressed,
            DEL_BTN.normal,
            DEL_BTN.hover,
            DEL_BTN.pressed,
            TITLEBAR_TEX,
            FOOTER_TEX,
            SYS_BASE_OFF_TEX,
            SYS_BASE_ON_TEX,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    const NOW: u64 = 1_700_000_000;

    fn character(slot: i8, name: &str) -> CharacterInfo {
        CharacterInfo {
            gid: slot as u32 + 1,
            name: name.into(),
            class: 7,
            base_level: 50,
            base_exp: 12345,
            job_level: 42,
            map: "prontera".into(),
            slot,
            head: 1,
            hair_color: 0,
            weapon: 2,
            head_top: 0,
            head_mid: 0,
            head_bottom: 0,
            shield: 0,
            sex: 1,
            hp: 3000,
            max_hp: 3500,
            sp: 100,
            max_sp: 150,
            str: 50,
            agi: 30,
            vit: 40,
            int: 10,
            dex: 20,
            luk: 10,
            effect_state: 0,
            zeny: 0,
            delete_date: 0,
        }
    }

    fn pending(slot: i8, name: &str) -> CharacterInfo {
        CharacterInfo {
            delete_date: (NOW + 7200) as u32,
            ..character(slot, name)
        }
    }

    fn grid_win(characters: Vec<CharacterInfo>) -> CharSelectWindow {
        CharSelectWindow::new(characters, 20, 5, 4)
    }

    fn big_ctx() -> UiContext {
        UiContext::new(1280.0, 900.0)
    }

    /// One frame with no input, so the window origin and widget rects are known.
    fn settle(win: &mut CharSelectWindow, state: &mut StateCache) {
        let mut ctx = big_ctx();
        let mut ui = test_frame(&mut ctx, state);
        win.build(&mut ui);
    }

    fn cell_center(win: &CharSelectWindow, index_in_page: usize) -> (f32, f32) {
        let (x, y) = win.layout().cell_pos(index_in_page);
        (
            win.win_origin.0 + x + CELL_W / 2.0,
            win.win_origin.1 + y + CELL_H / 2.0,
        )
    }

    fn ok_button_center(win: &CharSelectWindow) -> (f32, f32) {
        let l = win.layout();
        (
            win.win_origin.0 + l.win_w - OK_RIGHT - BTN_W / 2.0,
            win.win_origin.1 + l.win_h - BTN_BOTTOM - BTN_H / 2.0,
        )
    }

    fn delete_button_center(win: &CharSelectWindow) -> (f32, f32) {
        let l = win.layout();
        (
            win.win_origin.0 + DEL_LEFT + BTN_W / 2.0,
            win.win_origin.1 + l.win_h - BTN_BOTTOM - BTN_H / 2.0,
        )
    }

    fn build_with_click(
        win: &mut CharSelectWindow,
        state: &mut StateCache,
        at: impl FnOnce(&CharSelectWindow) -> (f32, f32),
        double: bool,
    ) -> Vec<GameEvent> {
        settle(win, state);
        let at = at(win);
        let mut ctx = big_ctx();
        ctx.mouse_x = at.0;
        ctx.mouse_y = at.1;
        ctx.mouse_clicked = true;
        ctx.mouse_double_clicked = double;
        let mut ui = test_frame(&mut ctx, state);
        win.build(&mut ui)
    }

    fn build_with_keys(
        win: &mut CharSelectWindow,
        state: &mut StateCache,
        set: impl FnOnce(&mut UiContext),
    ) -> Vec<GameEvent> {
        let mut ctx = big_ctx();
        set(&mut ctx);
        let mut ui = test_frame(&mut ctx, state);
        win.build(&mut ui)
    }

    fn has_select(events: &[GameEvent]) -> bool {
        events
            .iter()
            .any(|e| matches!(e, GameEvent::RequestSelectCharacter { .. }))
    }

    #[test]
    fn grid_layout_5x4_geometry() {
        let l = grid_layout(5, 4);

        assert_eq!((l.win_w, l.win_h), (576.0, 664.0));
        assert_eq!(l.cell_pos(0), (16.0, 30.0));
        assert_eq!(l.cell_pos(19), (456.0, 408.0));
    }

    #[test]
    fn grid_layout_scales_with_cols_and_rows() {
        assert_eq!(grid_layout(8, 2).win_w, 8.0 * 104.0 + 7.0 * 6.0 + 32.0);

        let narrow = grid_layout(2, 2);
        assert_eq!(narrow.win_w, 576.0);
        let grid_w = 2.0 * 104.0 + 6.0;
        assert_eq!(narrow.grid_x, (576.0 - grid_w) / 2.0);
    }

    #[test]
    fn grid_pages_follow_total_slots() {
        assert_eq!(CharSelectWindow::new(vec![], 20, 5, 4).pages(), 1);
        assert_eq!(CharSelectWindow::new(vec![], 30, 5, 4).pages(), 2);
        let zero_total = CharSelectWindow::new(vec![], 0, 5, 4);
        assert_eq!(zero_total.total_slots(), 20);
        assert_eq!(zero_total.pages(), 1);
    }

    #[test]
    fn grid_keyboard_navigation() {
        let mut state = StateCache::new();
        let mut win = CharSelectWindow::new(vec![], 30, 5, 4);

        win.select(4);
        build_with_keys(&mut win, &mut state, |c| c.key_right = true);
        assert_eq!(win.selected_slot(), 5);

        win.select(2);
        build_with_keys(&mut win, &mut state, |c| c.key_down = true);
        assert_eq!(win.selected_slot(), 7);

        win.select(2);
        build_with_keys(&mut win, &mut state, |c| c.key_up = true);
        assert_eq!(win.selected_slot(), 2);

        win.select(0);
        build_with_keys(&mut win, &mut state, |c| c.key_left = true);
        assert_eq!(win.selected_slot(), 29);
        assert_eq!(win.page, 1);
    }

    #[test]
    fn grid_cells_past_total_slots_are_disabled() {
        let mut state = StateCache::new();
        let mut win = CharSelectWindow::new(vec![], 18, 5, 4);
        settle(&mut win, &mut state);

        let events = build_with_click(&mut win, &mut state, |w| cell_center(w, 19), true);
        assert_eq!(win.selected_slot(), 0, "a disabled cell cannot be selected");
        assert!(events.is_empty());

        win.select(19);
        assert_eq!(win.selected_slot(), 0, "select() refuses a disabled cell");
        win.selected = 19;
        let events = build_with_keys(&mut win, &mut state, |c| c.key_enter = true);
        assert!(events.is_empty(), "Enter on a disabled cell does nothing");
    }

    #[test]
    fn grid_enter_and_double_click_select_or_create() {
        let mut state = StateCache::new();
        let characters = (0..8).map(|i| character(i, "Hero")).collect();
        let mut win = grid_win(characters);

        let events = build_with_keys(&mut win, &mut state, |c| c.key_enter = true);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, GameEvent::RequestSelectCharacter { slot: 0 }))
        );

        win.select(9);
        let events = build_with_keys(&mut win, &mut state, |c| c.key_enter = true);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, GameEvent::RequestCreateCharacter { slot: 9 }))
        );

        settle(&mut win, &mut state);
        let events = build_with_click(&mut win, &mut state, |w| cell_center(w, 7), true);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, GameEvent::RequestSelectCharacter { slot: 7 }))
        );
    }

    #[test]
    fn grid_visible_slot_views_anchor_and_lock() {
        let mut state = StateCache::new();
        let characters = vec![
            character(0, "A"),
            pending(1, "B"),
            character(2, "C"),
            character(3, "D"),
            character(4, "E"),
            pending(5, "F"),
        ];
        let mut win = CharSelectWindow::new(characters, 8, 2, 2);
        settle(&mut win, &mut state);

        let views = win.visible_slot_views();
        assert_eq!(views.len(), 4);
        let layout = win.layout();
        for (i, view) in views.iter().enumerate() {
            let (x, y) = layout.cell_pos(i);
            assert_eq!(view.char_index, i);
            assert_eq!(
                view.anchor,
                [
                    win.win_origin.0 + x + CELL_W / 2.0,
                    win.win_origin.1 + y + CELL_H - 14.0
                ]
            );
            assert_eq!(view.locked, i == 1);
            assert_eq!(view.selected, i == 0);
        }

        win.select(5);
        let views = win.visible_slot_views();
        assert_eq!(
            views.iter().map(|v| v.char_index).collect::<Vec<_>>(),
            [4, 5]
        );
        assert_eq!(
            views.iter().map(|v| v.locked).collect::<Vec<_>>(),
            [false, true]
        );
        assert_eq!(views[1].selected, true);
    }

    #[test]
    fn pending_character_cannot_be_selected() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![pending(0, "Doomed")]);
        win.set_now_unix(NOW);

        let events = build_with_keys(&mut win, &mut state, |c| c.key_enter = true);
        assert!(!has_select(&events));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, GameEvent::RequestCreateCharacter { .. }))
        );

        settle(&mut win, &mut state);
        let events = build_with_click(&mut win, &mut state, |w| cell_center(w, 0), true);
        assert!(!has_select(&events));

        settle(&mut win, &mut state);
        let events = build_with_click(&mut win, &mut state, |w| ok_button_center(w), false);
        assert!(!has_select(&events));
    }

    #[test]
    fn pending_character_has_no_delete_button() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![pending(0, "Doomed")]);
        win.set_now_unix(NOW);

        settle(&mut win, &mut state);
        let events = build_with_click(&mut win, &mut state, |w| delete_button_center(w), false);

        assert!(win.delete_dialog.is_none());
        assert!(events.is_empty());
    }

    #[test]
    fn pending_character_lock_overlay_draws_above_sprite() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![pending(0, "Doomed")]);
        win.set_now_unix(NOW);
        let mut ctx = big_ctx();
        let mut ui = test_frame(&mut ctx, &mut state);
        win.build(&mut ui);

        let insert = win.sprite_insert_index().expect("index recorded");
        let dark = [0.0, 0.0, 0.0, 0.45];
        let overlay = ui.draw_calls[insert..]
            .iter()
            .any(|call| call.vertices.iter().all(|v| v.color == dark));
        assert!(overlay, "dark overlay must be drawn after the sprite pass");
        let lock = ui.draw_calls[insert..]
            .iter()
            .any(|call| call.vertices.iter().all(|v| v.color == LOCK_COLOR));
        assert!(lock, "lock icon must be drawn after the sprite pass");
        assert!(
            !ui.draw_calls[..insert]
                .iter()
                .any(|call| call.vertices.iter().all(|v| v.color == dark)),
            "overlay must not sit below the sprites"
        );
    }

    #[test]
    fn format_delete_remaining_cases() {
        let at = |delta: i64| (NOW as i64 + delta) as u32;
        assert_eq!(format_delete_remaining(0, NOW), "");
        assert_eq!(format_delete_remaining(at(90_061), NOW), "25h 1m");
        assert_eq!(format_delete_remaining(at(3599), NOW), "59m");
        assert_eq!(format_delete_remaining(at(30), NOW), "<1m");
        assert_eq!(format_delete_remaining(at(0), NOW), "Deleting");
        assert_eq!(format_delete_remaining(at(-5), NOW), "Deleting");
    }

    #[test]
    fn delete_button_opens_password_dialog_without_reserving() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![character(0, "Knight")]);
        let gid = win.characters[0].gid;

        settle(&mut win, &mut state);
        let events = build_with_click(&mut win, &mut state, |w| delete_button_center(w), false);
        assert!(win.delete_dialog.is_some());
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, GameEvent::RequestDeleteCharacterReserve { .. }))
        );

        let events = build_with_keys(&mut win, &mut state, |c| c.key_enter = true);
        assert!(events.iter().any(|e| matches!(
            e,
            GameEvent::RequestDeleteCharacterConfirm { gid: g, .. } if *g == gid
        )));
    }

    #[test]
    fn mark_pending_deletion_keeps_character_locked() {
        let mut win = grid_win(vec![character(0, "Knight"), character(1, "Mage")]);
        let gid = win.characters[0].gid;
        win.open_delete_dialog(gid, 0);

        win.mark_pending_deletion(gid, 1_700_086_400);

        assert_eq!(win.characters.len(), 2);
        assert_eq!(win.characters[0].delete_date, 1_700_086_400);
        assert!(win.characters[0].is_pending_deletion());
        assert!(win.delete_dialog.is_none());

        win.mark_pending_deletion(9999, 5);
        assert_eq!(win.characters[1].delete_date, 0);
    }

    #[test]
    fn char_select_escape_returns_to_login() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![character(0, "Knight")]);

        let events = build_with_keys(&mut win, &mut state, |c| c.key_escape = true);

        assert!(events.iter().any(|e| matches!(e, GameEvent::BackToLogin)));
    }

    #[test]
    fn char_select_cancel_button_returns_to_login() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![character(0, "Knight")]);
        settle(&mut win, &mut state);
        let l = win.layout();
        let cancel = (
            win.win_origin.0 + l.win_w - CANCEL_RIGHT - BTN_W / 2.0,
            win.win_origin.1 + l.win_h - BTN_BOTTOM - BTN_H / 2.0,
        );

        let events = build_with_click(&mut win, &mut state, |_| cancel, false);

        assert!(events.iter().any(|e| matches!(e, GameEvent::BackToLogin)));
    }

    #[test]
    fn arrow_keys_move_selection_across_cells() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![character(0, "Knight"), character(2, "Hunter")]);
        assert_eq!(win.selected_slot(), 0);

        build_with_keys(&mut win, &mut state, |c| c.key_right = true);

        assert_eq!(win.selected_slot(), 1);
    }

    #[test]
    fn enter_on_empty_cell_requests_create() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![character(0, "Knight")]);
        win.move_selection(1);
        assert_eq!(win.selected_slot(), 1);

        let events = build_with_keys(&mut win, &mut state, |c| c.key_enter = true);

        assert!(
            events
                .iter()
                .any(|e| matches!(e, GameEvent::RequestCreateCharacter { slot: 1 }))
        );
    }

    #[test]
    fn preselect_slot_restores_page_and_cell() {
        let characters = (0..9i8).map(|i| character(i, "Hero")).collect();
        let mut win = CharSelectWindow::new(characters, 12, 2, 2);
        assert_eq!(win.selected_slot(), 0);

        win.preselect_slot(Some(7));
        assert_eq!(win.page, 1);
        assert_eq!(win.selected_slot(), 7);

        win.preselect_slot(Some(99));
        assert_eq!(win.selected_slot(), 7);
    }

    #[test]
    fn preselect_slot_ignores_indices_past_the_character_list() {
        let mut win = grid_win(vec![character(0, "Knight")]);
        win.preselect_slot(Some(5));
        assert_eq!(win.selected_slot(), 0);
    }

    #[test]
    fn open_delete_dialog_confirms_and_blocks_selection() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![character(0, "Knight")]);
        let gid = win.characters[0].gid;
        win.open_delete_dialog(gid, 0);

        let events = build_with_keys(&mut win, &mut state, |c| c.key_enter = true);

        assert!(events.iter().any(|e| matches!(
            e,
            GameEvent::RequestDeleteCharacterConfirm { gid: g, .. } if *g == gid
        )));
        assert!(!has_select(&events));
    }

    #[test]
    fn delete_dialog_sprites_insert_before_dialog_draw_calls() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![character(0, "Knight")]);
        let gid = win.characters[0].gid;
        win.open_delete_dialog(gid, 0);

        let mut ctx = big_ctx();
        let mut ui = test_frame(&mut ctx, &mut state);
        win.build(&mut ui);

        let insert = win.sprite_insert_index().expect("index recorded");
        assert!(insert < ui.draw_calls.len());
    }

    #[test]
    fn delete_dialog_escape_cancels_without_leaving_screen() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![character(0, "Knight")]);
        let gid = win.characters[0].gid;
        win.open_delete_dialog(gid, 0);

        let events = build_with_keys(&mut win, &mut state, |c| c.key_escape = true);

        // PL-57: nothing is reserved before the password is accepted, so there is
        // nothing to cancel on the server.
        assert!(win.delete_dialog.is_none());
        assert!(!has_cancel_request(&events, gid));
        assert!(!events.iter().any(|e| matches!(e, GameEvent::BackToLogin)));
    }

    fn dialog_cancel_button_center(win: &CharSelectWindow) -> (f32, f32) {
        let l = win.layout();
        let dialog_x = win.win_origin.0 + (l.win_w - DIALOG_W) / 2.0;
        let dialog_y = win.win_origin.1 + (l.win_h - DIALOG_H) / 2.0;
        let footer_y = dialog_y + DIALOG_H - DIALOG_FOOTER_H;
        (
            dialog_x + DIALOG_W - CANCEL_RIGHT - BTN_W / 2.0,
            footer_y + DIALOG_FOOTER_H / 2.0,
        )
    }

    fn has_cancel_request(events: &[GameEvent], gid: u32) -> bool {
        events
            .iter()
            .any(|e| matches!(e, GameEvent::RequestDeleteCharacterCancel { gid: g } if *g == gid))
    }

    fn expired(slot: i8, name: &str) -> CharacterInfo {
        CharacterInfo {
            delete_date: NOW as u32,
            ..character(slot, name)
        }
    }

    #[test]
    fn pending_character_undo_button_requests_cancel() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![pending(0, "Doomed")]);
        win.set_now_unix(NOW);
        let gid = win.characters[0].gid;

        let events = build_with_click(&mut win, &mut state, |w| ok_button_center(w), false);

        assert_eq!(events.len(), 1, "unexpected events: {events:?}");
        assert!(has_cancel_request(&events, gid));
        assert!(!has_select(&events));
    }

    #[test]
    fn undo_ignored_while_cancel_in_flight() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![pending(0, "Doomed")]);
        win.set_now_unix(NOW);
        let first = build_with_click(&mut win, &mut state, |w| ok_button_center(w), false);
        assert_eq!(first.len(), 1);

        let events = build_with_click(&mut win, &mut state, |w| ok_button_center(w), false);

        assert!(events.is_empty(), "unexpected events: {events:?}");
    }

    #[test]
    fn expired_pending_character_has_no_undo_button() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![expired(0, "Gone")]);
        win.set_now_unix(NOW);

        let events = build_with_click(&mut win, &mut state, |w| ok_button_center(w), false);

        assert!(events.is_empty(), "unexpected events: {events:?}");
    }

    #[test]
    fn cancel_success_unlocks_character() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![pending(0, "Doomed")]);
        win.set_now_unix(NOW);
        let gid = win.characters[0].gid;

        win.apply_cancel_deletion_result(gid, true);

        assert_eq!(win.characters[0].delete_date, 0);
        assert!(!win.is_locked(0));
        assert_eq!(win.delete_status.as_deref(), Some("Deletion cancelled."));
        let events = build_with_keys(&mut win, &mut state, |c| c.key_enter = true);
        assert!(has_select(&events));
    }

    #[test]
    fn cancel_failure_keeps_lock_and_allows_retry() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![pending(0, "Doomed")]);
        win.set_now_unix(NOW);
        let gid = win.characters[0].gid;
        let first = build_with_click(&mut win, &mut state, |w| ok_button_center(w), false);
        assert!(has_cancel_request(&first, gid));
        let locked_until = win.characters[0].delete_date;

        win.apply_cancel_deletion_result(gid, false);

        assert_eq!(win.characters[0].delete_date, locked_until);
        assert!(win.is_locked(0));
        assert_eq!(
            win.delete_status.as_deref(),
            Some("Failed to cancel deletion.")
        );
        let retry = build_with_click(&mut win, &mut state, |w| ok_button_center(w), false);
        assert!(has_cancel_request(&retry, gid));
    }

    #[test]
    fn cancel_result_for_unknown_gid_is_ignored() {
        let mut win = grid_win(vec![pending(0, "Doomed"), character(1, "Knight")]);
        win.set_now_unix(NOW);
        let before: Vec<u32> = win.characters.iter().map(|c| c.delete_date).collect();

        win.apply_cancel_deletion_result(9999, true);

        let after: Vec<u32> = win.characters.iter().map(|c| c.delete_date).collect();
        assert_eq!(before, after);
        assert!(win.is_locked(0));
    }

    #[test]
    fn delete_dialog_cancel_button_sends_nothing() {
        let mut state = StateCache::new();
        let mut win = grid_win(vec![character(0, "Knight")]);
        let gid = win.characters[0].gid;
        win.open_delete_dialog(gid, 0);

        let events = build_with_click(
            &mut win,
            &mut state,
            |w| dialog_cancel_button_center(w),
            false,
        );

        assert!(win.delete_dialog.is_none());
        assert!(events.is_empty(), "unexpected events: {events:?}");
    }
}
