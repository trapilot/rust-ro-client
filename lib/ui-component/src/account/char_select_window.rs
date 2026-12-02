use crate::Window;
use crate::helper::window_chrome::{
    FOOTER_TEX, SYS_BASE_OFF_TEX, SYS_BASE_ON_TEX, TITLEBAR_TEX, draw_container, draw_footer,
    draw_titlebar, text_color,
};
use ragnarok_game::event::{CharacterInfo, GameEvent};
use ragnarok_game::job_class::job_class_name;
use ragnarok_ui::draw::{self, DrawCall, TextureRef};
use ragnarok_ui::frame::{ButtonTextures, TextInputBg, UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;
use ragnarok_ui::text_input::TextInput;

const WIN_W: f32 = 576.0;
const WIN_H: f32 = 342.0;
const TITLE_BAR_H: f32 = 22.0;

const SLOTS_PER_PAGE: usize = 3;
const DEFAULT_MAX_SLOTS: usize = 9;

const SLOT_W: f32 = 126.0;
const SLOT_H: f32 = 132.0;
const SLOT_TOP: f32 = 44.0;
const SLOT_LEFTS: [f32; 3] = [60.0, 224.0, 386.0];
const SPRITE_ANCHOR_X: f32 = 63.0;
const SPRITE_ANCHOR_Y: f32 = 110.0;

const BOX_W: f32 = 139.0;
const BOX_H: f32 = 144.0;
const BOX_TOP: f32 = 40.0;
const BOX_DX: f32 = -5.0;

const ARROW_W: f32 = 13.0;
const ARROW_H: f32 = 13.0;
const ARROW_TOP: f32 = 105.0;
const ARROW_MARGIN: f32 = 40.0;

const BTN_W: f32 = 42.0;
const BTN_H: f32 = 20.0;
const BTN_BOTTOM: f32 = 4.0;
const OK_RIGHT: f32 = 50.0;
const CANCEL_RIGHT: f32 = 4.0;
const DEL_LEFT: f32 = 4.0;

const PANEL_Y: f32 = 204.0;
const VAL_COL1_X: f32 = 68.0;
const VAL_COL2_X: f32 = 216.0;
const ROW_YS: [f32; 6] = [2.0, 18.0, 34.0, 50.0, 66.0, 82.0];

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

const DIALOG_W: f32 = 300.0;
const DIALOG_H: f32 = 140.0;
const DIALOG_TITLE_H: f32 = 17.0;
const DIALOG_FOOTER_H: f32 = 30.0;
const PASSWORD_MAX_LEN: usize = 23;

const WIN_TEXTURE: &str = ragnarok_resources::ui::login::WIN_SELECT;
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
const SLOT_BORDER_COLOR: [f32; 4] = [0.78, 0.80, 0.86, 1.0];

/// One occupied, on-screen slot the client uses to place the animated sprite.
pub struct CharSlotView {
    pub char_index: usize,
    pub anchor: [f32; 2],
    pub selected: bool,
    pub locked: bool,
}

pub const CELL_W: f32 = 104.0;
pub const CELL_H: f32 = 120.0;
const CELL_GAP: f32 = 6.0;
const GRID_TOP: f32 = TITLE_BAR_H + 8.0;
const PANEL_H: f32 = 100.0;
const FOOTER_H: f32 = 28.0;
const MIN_WIN_W: f32 = 576.0;
const SPRITE_BOTTOM_MARGIN: f32 = 14.0;
const LOCK_COLOR: [f32; 4] = [0.95, 0.8, 0.2, 1.0];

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
    pub fn cell_pos(&self, _index_in_page: usize) -> (f32, f32) {
        todo!()
    }
}

pub fn grid_layout(_cols: usize, _rows: usize) -> GridLayout {
    todo!()
}

pub fn format_delete_remaining(_delete_date: u32, _now_unix: u64) -> String {
    todo!()
}

/// Open only while a character is queued for deletion and awaiting the account
/// password confirmation (the reserved-deletion flow).
struct DeleteDialog {
    gid: u32,
    password: TextInput,
    error: Option<String>,
}

pub struct CharSelectWindow {
    pub characters: Vec<CharacterInfo>,
    pub max_slots: usize,
    page: usize,
    selected_col: usize,
    pub has_grf_textures: bool,
    win_origin: (f32, f32),
    delete_dialog: Option<DeleteDialog>,
    delete_status: Option<String>,
    sprite_insert_index: Option<usize>,
}

impl CharSelectWindow {
    pub fn new(
        characters: Vec<CharacterInfo>,
        _total_slots: usize,
        _cols: usize,
        _rows: usize,
    ) -> Self {
        Self {
            characters,
            max_slots: DEFAULT_MAX_SLOTS,
            page: 0,
            selected_col: 0,
            has_grf_textures: false,
            win_origin: (0.0, 0.0),
            delete_dialog: None,
            delete_status: None,
            sprite_insert_index: None,
        }
    }

    pub fn layout(&self) -> GridLayout {
        todo!()
    }

    pub fn total_slots(&self) -> usize {
        todo!()
    }

    pub fn select(&mut self, _slot: usize) {
        todo!()
    }

    pub fn sprite_insert_index(&self) -> Option<usize> {
        self.sprite_insert_index
    }

    /// Restore the previously selected slot (from persisted config), placing the
    /// cursor on its page. Ignored if the slot is out of range.
    pub fn preselect_slot(&mut self, slot: Option<u8>) {
        if let Some(slot) = slot {
            // Slots are list indices now, so only indices backed by a character are
            // worth restoring (a short list must not land the cursor on a blank box).
            let slot = slot as usize;
            if slot < self.characters.len() && slot < self.max_slots {
                self.page = slot / SLOTS_PER_PAGE;
                self.selected_col = slot % SLOTS_PER_PAGE;
            }
        }
    }

    pub fn open_delete_dialog(&mut self, gid: u32, _delete_reserved_date: i32) {
        // Idempotent: a server reserve-ack arriving after the user opened the dialog
        // and started typing must not reset the password field.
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

    pub fn set_now_unix(&mut self, _now_unix: u64) {}

    pub fn mark_pending_deletion(&mut self, _gid: u32, _delete_date: i32) {
        todo!()
    }

    pub fn remove_character(&mut self, gid: u32) {
        self.characters.retain(|c| c.gid != gid);
    }

    fn pages(&self) -> usize {
        self.max_slots.div_ceil(SLOTS_PER_PAGE).max(1)
    }

    fn selected_slot(&self) -> usize {
        self.page * SLOTS_PER_PAGE + self.selected_col
    }

    /// Characters are laid out in list order (not by their stored `char_num`), so
    /// slots left behind by deleted characters never leave gaps on screen.
    fn character_at(&self, slot: usize) -> Option<&CharacterInfo> {
        self.characters.get(slot)
    }

    fn move_selection(&mut self, delta: i32) {
        let count = self.max_slots as i32;
        if count == 0 {
            return;
        }
        let cur = self.selected_slot() as i32;
        let next = (cur + delta).rem_euclid(count) as usize;
        self.page = next / SLOTS_PER_PAGE;
        self.selected_col = next % SLOTS_PER_PAGE;
    }

    /// Occupied slots on the current page, in screen space, for the sprite pass.
    pub fn visible_slot_views(&self) -> Vec<CharSlotView> {
        let mut out = Vec::new();
        for col in 0..SLOTS_PER_PAGE {
            let slot = self.page * SLOTS_PER_PAGE + col;
            if slot < self.characters.len() {
                out.push(CharSlotView {
                    char_index: slot,
                    anchor: [
                        self.win_origin.0 + SLOT_LEFTS[col] + SPRITE_ANCHOR_X,
                        self.win_origin.1 + SLOT_TOP + SPRITE_ANCHOR_Y,
                    ],
                    selected: col == self.selected_col,
                    locked: false,
                });
            }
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
        }

        let prev_grf = ui.has_grf_textures;
        ui.has_grf_textures = self.has_grf_textures;
        if self.has_grf_textures {
            self.build_grf(ui, &mut events);
        } else {
            self.build_fallback(ui, &mut events);
        }
        ui.has_grf_textures = prev_grf;

        self.sprite_insert_index = Some(ui.draw_calls.len());

        if modal {
            self.build_delete_dialog(ui, &mut events);
            return events;
        }

        let slot = self.selected_slot();
        let occupied = self.character_at(slot).is_some();
        if ui.ctx.key_enter {
            events.push(if occupied {
                GameEvent::RequestSelectCharacter { slot: slot as u8 }
            } else {
                GameEvent::RequestCreateCharacter { slot: slot as u8 }
            });
        }
        if ui.ctx.key_escape {
            events.push(GameEvent::BackToServerSelect);
        }

        events
    }

    fn build_grf(&mut self, ui: &mut UiFrame, events: &mut Vec<GameEvent>) {
        let win = ui.window_account(CHAR_SELECT_WINDOW_ID, WIN_W, WIN_H, TITLE_BAR_H);
        self.win_origin = (win.x, win.y);

        push_quad(
            ui,
            win.x,
            win.y,
            WIN_W,
            WIN_H,
            TextureRef::Named(WIN_TEXTURE.to_string()),
        );

        self.build_slots(ui, win.x, win.y, true, events);
        self.build_arrows(ui, win.x, win.y);
        self.build_info_panel(ui, win.x, win.y);
        self.build_buttons(ui, win.x, win.y, events);
    }

    fn build_fallback(&mut self, ui: &mut UiFrame, events: &mut Vec<GameEvent>) {
        let win = ui.window_account(CHAR_SELECT_WINDOW_ID, WIN_W, WIN_H, TITLE_BAR_H);
        self.win_origin = (win.x, win.y);

        push_color_quad(ui, win.x, win.y, WIN_W, WIN_H, [0.08, 0.08, 0.12, 0.95]);
        let title = "Character Select";
        let tw = ui.atlas.measure_text(title);
        ui.text(
            win.x + (WIN_W - tw) / 2.0,
            win.y + ui.atlas.line_height,
            title,
            [1.0, 1.0, 1.0, 1.0],
        );

        self.build_slots(ui, win.x, win.y, false, events);
        self.build_arrows(ui, win.x, win.y);
        self.build_info_panel(ui, win.x, win.y);
        self.build_buttons(ui, win.x, win.y, events);
    }

    fn build_slots(
        &mut self,
        ui: &mut UiFrame,
        ox: f32,
        oy: f32,
        grf: bool,
        events: &mut Vec<GameEvent>,
    ) {
        for col in 0..SLOTS_PER_PAGE {
            let slot_rect = Rect::new(ox + SLOT_LEFTS[col], oy + SLOT_TOP, SLOT_W, SLOT_H);

            if !grf {
                push_border(ui, slot_rect, SLOT_BORDER_COLOR);
            }

            let resp = ui.interact(
                WidgetId(CHAR_SELECT_WINDOW_ID.0 + 10 + col as u32),
                slot_rect,
            );
            if resp.hovered() {
                ui.any_interactive_hovered = true;
            }
            if resp.clicked() && self.delete_dialog.is_none() {
                self.selected_col = col;
            }
            if resp.double_clicked() && self.delete_dialog.is_none() {
                self.selected_col = col;
                let slot = self.page * SLOTS_PER_PAGE + col;
                events.push(if self.character_at(slot).is_some() {
                    GameEvent::RequestSelectCharacter { slot: slot as u8 }
                } else {
                    GameEvent::RequestCreateCharacter { slot: slot as u8 }
                });
            }

            if col == self.selected_col {
                if grf {
                    push_quad(
                        ui,
                        ox + SLOT_LEFTS[col] + BOX_DX,
                        oy + BOX_TOP,
                        BOX_W,
                        BOX_H,
                        TextureRef::Named(BOX_TEXTURE.to_string()),
                    );
                } else {
                    push_border(ui, slot_rect, [0.5, 0.62, 0.9, 1.0]);
                }
            }
        }
    }

    fn build_arrows(&mut self, ui: &mut UiFrame, ox: f32, oy: f32) {
        if self.pages() <= 1 || self.delete_dialog.is_some() {
            return;
        }
        let left = Rect::new(ox + ARROW_MARGIN, oy + ARROW_TOP, ARROW_W, ARROW_H);
        let right = Rect::new(
            ox + WIN_W - ARROW_MARGIN - ARROW_W,
            oy + ARROW_TOP,
            ARROW_W,
            ARROW_H,
        );
        if ui.button(ARROW_L_ID, left, &ARROW_L_BTN, "<").clicked() {
            self.move_selection(-(SLOTS_PER_PAGE as i32));
        }
        if ui.button(ARROW_R_ID, right, &ARROW_R_BTN, ">").clicked() {
            self.move_selection(SLOTS_PER_PAGE as i32);
        }
    }

    fn build_info_panel(&mut self, ui: &mut UiFrame, ox: f32, oy: f32) {
        let Some(ch) = self.character_at(self.selected_slot()) else {
            return;
        };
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
            let ty = oy + PANEL_Y + y + ui.atlas.line_height / 1.5;
            ui.text(ox + VAL_COL1_X, ty, &left[i], TEXT_COLOR);
            ui.text(ox + VAL_COL2_X, ty, &right[i], TEXT_COLOR);
        }
    }

    fn build_buttons(&mut self, ui: &mut UiFrame, ox: f32, oy: f32, events: &mut Vec<GameEvent>) {
        let btn_y = oy + WIN_H - BTN_BOTTOM - BTN_H;
        let modal = self.delete_dialog.is_some();
        let slot = self.selected_slot();
        let selected = self.character_at(slot);
        let occupied = selected.is_some();
        let selected_gid = selected.map(|c| c.gid);

        let cancel = Rect::new(ox + WIN_W - CANCEL_RIGHT - BTN_W, btn_y, BTN_W, BTN_H);
        if ui
            .button(CANCEL_ID, cancel, &CANCEL_BTN, "Cancel")
            .clicked()
            && !modal
        {
            events.push(GameEvent::BackToServerSelect);
        }

        let action = Rect::new(ox + WIN_W - OK_RIGHT - BTN_W, btn_y, BTN_W, BTN_H);
        if occupied {
            if ui.button(OK_ID, action, &OK_BTN, "OK").clicked() && !modal {
                events.push(GameEvent::RequestSelectCharacter { slot: slot as u8 });
            }
            let del = Rect::new(ox + DEL_LEFT, btn_y, BTN_W, BTN_H);
            if ui.button(DEL_ID, del, &DEL_BTN, "del").clicked() && !modal {
                if let Some(gid) = selected_gid {
                    self.open_delete_dialog(gid, 0);
                    events.push(GameEvent::RequestDeleteCharacterReserve { gid });
                }
            }
        } else if ui.button(MAKE_ID, action, &MAKE_BTN, "Make").clicked() && !modal {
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
        let dx = ox + (WIN_W - DIALOG_W) / 2.0;
        let dy = oy + (WIN_H - DIALOG_H) / 2.0;
        let grf = self.has_grf_textures;
        let fg = text_color(grf);

        push_color_quad(ui, ox, oy, WIN_W, WIN_H, [0.0, 0.0, 0.0, 0.55]);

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
            events.push(GameEvent::RequestDeleteCharacterCancel { gid });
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

impl Window for CharSelectWindow {
    fn has_grf_textures(&self) -> bool {
        self.has_grf_textures
    }
    fn set_has_grf_textures(&mut self, value: bool) {
        self.has_grf_textures = value;
    }

    fn window_size(&self) -> (f32, f32) {
        (WIN_W, WIN_H)
    }

    fn grf_texture_paths() -> Vec<&'static str> {
        vec![
            WIN_TEXTURE,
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

        assert!(events.iter().any(|e| matches!(
            e,
            GameEvent::RequestDeleteCharacterCancel { gid: g } if *g == gid
        )));
        assert!(!events.iter().any(|e| matches!(e, GameEvent::BackToLogin)));
    }
}
