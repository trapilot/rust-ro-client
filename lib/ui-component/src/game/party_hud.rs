use crate::helper::wuxia_hud::{self, HP_BG, HP_FILL, TEXT, TEXT_GOLD, bar_fraction};
use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::event::GameEvent;
use ragnarok_game::party::{Party, PartyMember};
use ragnarok_ui::frame::{UiFrame, WidgetId};
use ragnarok_ui::rect::Rect;

pub const PARTY_HUD_WINDOW_ID: WidgetId = WidgetId(6200);
const ENTRY_ID_BASE: u32 = 6201;

const MAX_ENTRIES: usize = 11;
const COLUMN_X: f32 = 8.0;
const COLUMN_TOP: f32 = 160.0;
const ENTRY_W: f32 = 170.0;
const ENTRY_H: f32 = 44.0;
const ENTRY_STEP: f32 = 48.0;
const BOTTOM_MARGIN: f32 = 60.0;
const OFFLINE_ALPHA: f32 = 0.5;

#[derive(Debug, Clone, PartialEq)]
pub struct PartyHudEntry {
    pub aid: u32,
    pub name: String,
    pub leader: bool,
    pub online: bool,
    pub hp_fraction: Option<f32>,
    pub label: String,
}

/// The members other than the local player, in party order.
pub fn hud_entries(party: &Party, local_aid: u32) -> Vec<PartyHudEntry> {
    party
        .members
        .iter()
        .filter(|member| member.aid != local_aid)
        .take(MAX_ENTRIES)
        .map(hud_entry)
        .collect()
}

fn hud_entry(member: &PartyMember) -> PartyHudEntry {
    let (hp_fraction, label) = match (member.online, member.hp, member.max_hp) {
        (false, ..) => (None, "Offline".to_string()),
        (true, Some(hp), Some(max_hp)) => (
            Some(bar_fraction(hp.into(), max_hp.into())),
            format!("{hp}/{max_hp}"),
        ),
        (true, ..) => (None, bare_map_name(&member.map).to_string()),
    };
    PartyHudEntry {
        aid: member.aid,
        name: member.name.clone(),
        leader: member.leader,
        online: member.online,
        hp_fraction,
        label,
    }
}

fn bare_map_name(map: &str) -> &str {
    map.trim_end_matches(".gat").trim_end_matches(".rsw")
}

fn entry_rect(index: usize) -> Rect {
    let y = COLUMN_TOP + index as f32 * ENTRY_STEP;
    Rect::new(COLUMN_X, y, ENTRY_W, ENTRY_H)
}

/// How many of `entries` frames end above the bottom margin.
fn visible_count(entries: usize, screen_h: f32) -> usize {
    (0..entries)
        .take_while(|&index| {
            let r = entry_rect(index);
            r.y + r.h <= screen_h - BOTTOM_MARGIN
        })
        .count()
}

fn name_line(entry: &PartyHudEntry) -> (String, [f32; 4]) {
    if entry.leader {
        (format!("* {}", entry.name), TEXT_GOLD)
    } else {
        (entry.name.clone(), TEXT)
    }
}

fn draw_entry(ui: &mut UiFrame, r: Rect, entry: &PartyHudEntry) {
    let first_call = ui.draw_calls.len();

    wuxia_hud::draw_panel(ui, r);
    let portrait = Rect::new(r.x + 4.0, r.y + 4.0, 36.0, 36.0);
    wuxia_hud::draw_portrait(ui, portrait, &entry.name);
    let (name, color) = name_line(entry);
    let baseline = r.y + 6.0 + ui.atlas.ascent;
    ui.text(r.x + 46.0, baseline, &name, color);
    wuxia_hud::draw_bar(
        ui,
        Rect::new(r.x + 46.0, r.y + 24.0, 118.0, 10.0),
        entry.hp_fraction.unwrap_or(0.0),
        HP_FILL,
        HP_BG,
        Some(&entry.label),
    );

    if !entry.online {
        // The shared helpers take no tint, so fade what they just emitted.
        for call in &mut ui.draw_calls[first_call..] {
            for vertex in &mut call.vertices {
                vertex.color[3] *= OFFLINE_ALPHA;
            }
        }
    }
}

/// The other party members as a column of frames on the left edge.
#[derive(Default)]
pub struct PartyHudWindow {
    pub has_grf_textures: bool,
}

impl PartyHudWindow {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Window for PartyHudWindow {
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

impl InGameWindow for PartyHudWindow {
    fn build(&mut self, ui: &mut UiFrame, ctx: &mut BuildCtx) -> Vec<GameEvent> {
        // Claimed even with no party, so windows opened before joining one stay
        // above the frames.
        ui.ensure_in_z_order(PARTY_HUD_WINDOW_ID);

        let entries = ctx
            .party
            .map_or_else(Vec::new, |party| hud_entries(party, ctx.local_aid));
        let shown = visible_count(entries.len(), ui.ctx.screen_height);
        if shown == 0 {
            return Vec::new();
        }

        // Joins the z-order without being draggable, so a window moved over the
        // frames takes the pointer from them.
        let last = entry_rect(shown - 1);
        let height = last.y + last.h - COLUMN_TOP;
        ui.window_fixed(PARTY_HUD_WINDOW_ID, ENTRY_W, height, COLUMN_X, COLUMN_TOP);

        for (index, entry) in entries.iter().take(shown).enumerate() {
            let r = entry_rect(index);
            ui.interact(WidgetId(ENTRY_ID_BASE + index as u32), r);
            draw_entry(ui, r, entry);
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helper::wuxia_hud::{TEXT, TEXT_GOLD};
    use ragnarok_game::character::Character;
    use ragnarok_game::data_table::DataTable;
    use ragnarok_game::party::PartyMember;
    use ragnarok_ui::context::UiContext;
    use ragnarok_ui::state::StateCache;
    use ragnarok_ui::test_support::test_frame;

    const LOCAL_AID: u32 = 1;
    const IN_FIRST_ENTRY: (f32, f32) = (20.0, 170.0);

    fn member(aid: u32) -> PartyMember {
        PartyMember {
            aid,
            name: format!("member{aid}"),
            map: "prontera".to_string(),
            leader: false,
            online: true,
            hp: Some(50),
            max_hp: Some(100),
            x: 0,
            y: 0,
            has_live_position: false,
        }
    }

    fn party(members: Vec<PartyMember>) -> Party {
        let mut party = Party::new("Adventurers".to_string());
        party.members = members;
        party
    }

    fn party_of(size: u32) -> Party {
        party((1..=size).map(member).collect())
    }

    fn only_entry(other: PartyMember) -> PartyHudEntry {
        let mut entries = hud_entries(&party(vec![member(LOCAL_AID), other]), LOCAL_AID);
        assert_eq!(entries.len(), 1);
        entries.remove(0)
    }

    #[test]
    fn lists_the_other_members_in_stored_order_with_their_hp() {
        let mut offline = member(3);
        offline.online = false;
        let entries = hud_entries(
            &party(vec![member(LOCAL_AID), member(2), offline]),
            LOCAL_AID,
        );

        assert_eq!(
            entries,
            vec![
                PartyHudEntry {
                    aid: 2,
                    name: "member2".to_string(),
                    leader: false,
                    online: true,
                    hp_fraction: Some(0.5),
                    label: "50/100".to_string(),
                },
                PartyHudEntry {
                    aid: 3,
                    name: "member3".to_string(),
                    leader: false,
                    online: false,
                    hp_fraction: None,
                    label: "Offline".to_string(),
                },
            ]
        );
    }

    #[test]
    fn an_online_member_without_hp_shows_the_map_they_are_on() {
        for (hp, max_hp) in [(None, None), (None, Some(100)), (Some(50), None)] {
            let mut other = member(2);
            other.map = "prt_fild08".to_string();
            other.hp = hp;
            other.max_hp = max_hp;
            let entry = only_entry(other);
            assert_eq!(entry.hp_fraction, None, "{hp:?}/{max_hp:?}");
            assert_eq!(entry.label, "prt_fild08", "{hp:?}/{max_hp:?}");
        }
    }

    #[test]
    fn the_map_label_drops_the_server_file_extension() {
        let mut other = member(2);
        other.map = "prt_fild08.gat".to_string();
        other.hp = None;
        assert_eq!(only_entry(other).label, "prt_fild08");
    }

    #[test]
    fn a_zero_max_hp_is_an_empty_bar() {
        let mut other = member(2);
        other.max_hp = Some(0);
        assert_eq!(only_entry(other).hp_fraction, Some(0.0));
    }

    #[test]
    fn only_a_non_local_leader_is_marked() {
        let mut leader = member(3);
        leader.leader = true;
        let entries = hud_entries(
            &party(vec![member(LOCAL_AID), member(2), leader]),
            LOCAL_AID,
        );
        let marked: Vec<bool> = entries.iter().map(|e| e.leader).collect();
        assert_eq!(marked, vec![false, true]);

        let mut me = member(LOCAL_AID);
        me.leader = true;
        let entries = hud_entries(&party(vec![me, member(2), member(3)]), LOCAL_AID);
        assert!(entries.iter().all(|e| !e.leader));
    }

    #[test]
    fn the_leader_name_is_starred_and_gold() {
        let mut entry = PartyHudEntry {
            aid: 2,
            name: "Lidia".to_string(),
            leader: false,
            online: true,
            hp_fraction: None,
            label: String::new(),
        };
        assert_eq!(name_line(&entry), ("Lidia".to_string(), TEXT));
        entry.leader = true;
        assert_eq!(name_line(&entry), ("* Lidia".to_string(), TEXT_GOLD));
    }

    #[test]
    fn at_most_eleven_others_are_listed() {
        assert_eq!(hud_entries(&party_of(12), LOCAL_AID).len(), 11);
        assert_eq!(hud_entries(&party_of(14), LOCAL_AID).len(), 11);
    }

    #[test]
    fn only_entries_above_the_bottom_margin_fit() {
        assert_eq!(visible_count(11, 600.0), 8);
        assert_eq!(visible_count(3, 600.0), 3);
        assert_eq!(visible_count(5, 150.0), 0);
        // The eighth entry ends at y = 540, exactly on the limit.
        assert_eq!(visible_count(11, 599.0), 7);
    }

    struct Built {
        events: usize,
        pointer_taken: bool,
        draw_calls: usize,
        max_alpha: f32,
    }

    fn click(party: Option<&Party>, (x, y): (f32, f32)) -> Built {
        let mut character = Character::new();
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = x;
        ctx.mouse_y = y;
        ctx.mouse_clicked = true;
        let mut ui = test_frame(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        build_ctx.party = party;
        build_ctx.local_aid = LOCAL_AID;
        let events = PartyHudWindow::new().build(&mut ui, &mut build_ctx);
        Built {
            events: events.len(),
            pointer_taken: ui.any_hovered,
            draw_calls: ui.draw_calls.len(),
            max_alpha: ui
                .draw_calls
                .iter()
                .flat_map(|call| &call.vertices)
                .map(|v| v.color[3])
                .fold(0.0, f32::max),
        }
    }

    #[test]
    fn nothing_shows_without_other_members() {
        let alone = party_of(1);
        let empty = party_of(0);
        for party in [None, Some(&alone), Some(&empty)] {
            let built = click(party, IN_FIRST_ENTRY);
            assert_eq!(built.events, 0);
            assert!(!built.pointer_taken);
            assert_eq!(built.draw_calls, 0);
        }
    }

    #[test]
    fn a_frame_keeps_the_click_from_the_world_without_emitting_anything() {
        let party = party_of(3);
        // Second entry spans y 208..252.
        for point in [IN_FIRST_ENTRY, (20.0, 230.0)] {
            let built = click(Some(&party), point);
            assert!(built.pointer_taken, "{point:?}");
            assert_eq!(built.events, 0);
        }
        for point in [(200.0, 170.0), (20.0, 270.0), (20.0, 206.0)] {
            assert!(!click(Some(&party), point).pointer_taken, "{point:?}");
        }
    }

    #[test]
    fn entries_past_the_bottom_margin_are_not_built() {
        let party = party_of(12);
        // Eighth entry spans y 496..540, a ninth would start at 544.
        assert!(click(Some(&party), (20.0, 520.0)).pointer_taken);
        assert!(!click(Some(&party), (20.0, 560.0)).pointer_taken);
    }

    #[test]
    fn an_offline_frame_is_drawn_at_half_alpha() {
        let mut offline = member(2);
        offline.online = false;
        let away = party(vec![member(LOCAL_AID), offline]);
        let here = party_of(2);

        assert_eq!(click(Some(&here), IN_FIRST_ENTRY).max_alpha, 1.0);
        assert_eq!(click(Some(&away), IN_FIRST_ENTRY).max_alpha, 0.5);
    }

    #[test]
    fn escape_is_never_claimed() {
        let party = party_of(3);
        let mut character = Character::new();
        let data = DataTable::new();
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        build_ctx.party = Some(&party);
        assert!(!PartyHudWindow::new().wants_escape(&build_ctx));
    }

    /// A window opened while the player had no party must stay above the frames
    /// that appear when they join one.
    #[test]
    fn a_window_opened_before_joining_a_party_takes_the_pointer_over_the_frames() {
        const COVER: WidgetId = WidgetId(9000);
        let party = party_of(2);
        let mut win = PartyHudWindow::new();
        let mut character = Character::new();
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = IN_FIRST_ENTRY.0;
        ctx.mouse_y = IN_FIRST_ENTRY.1;

        let mut frame = |joined: Option<&Party>, ctx: &mut UiContext| {
            let mut ui = test_frame(ctx, &mut state);
            let z_order = ui.get_z_order();
            ui.compute_hovered_window(&z_order);
            let mut build_ctx = BuildCtx::test(&mut character, &data);
            build_ctx.party = joined;
            build_ctx.local_aid = LOCAL_AID;
            win.build(&mut ui, &mut build_ctx);
            let taken_by_hud = ui.any_hovered;
            ui.window_fixed(COVER, 300.0, 300.0, 0.0, 0.0);
            taken_by_hud
        };

        frame(None, &mut ctx);
        frame(Some(&party), &mut ctx);
        assert!(!frame(Some(&party), &mut ctx));
    }

    // RO QA adversarial tests (PL-34).

    fn built_frame(party: &Party, local_aid: u32) -> Vec<ragnarok_ui::draw::DrawCall> {
        let mut character = Character::new();
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        let mut ui = test_frame(&mut ctx, &mut state);
        let mut build_ctx = BuildCtx::test(&mut character, &data);
        build_ctx.party = Some(party);
        build_ctx.local_aid = local_aid;
        PartyHudWindow::new().build(&mut ui, &mut build_ctx);
        std::mem::take(&mut ui.draw_calls)
    }

    #[test]
    fn qa_only_the_offline_frame_is_dimmed_in_a_mixed_party() {
        let mut offline = member(3);
        offline.online = false;
        let calls = built_frame(
            &party(vec![member(LOCAL_AID), member(2), offline]),
            LOCAL_AID,
        );
        let alphas = |in_band: &dyn Fn(f32) -> bool| -> Vec<f32> {
            calls
                .iter()
                .filter(|c| c.vertices.iter().all(|v| in_band(v.position[1])))
                .flat_map(|c| c.vertices.iter().map(|v| v.color[3]))
                .collect()
        };
        // Entry 0 spans y 160..204, entry 1 spans y 208..252.
        let first = alphas(&|y| y < 206.0);
        let second = alphas(&|y| y >= 206.0);
        assert!(!first.is_empty() && !second.is_empty());
        assert_eq!(first.iter().cloned().fold(0.0, f32::max), 1.0);
        assert_eq!(second.iter().cloned().fold(0.0, f32::max), 0.5);
    }

    #[test]
    fn qa_an_unknown_local_aid_lists_every_member_capped_at_eleven() {
        let entries = hud_entries(&party_of(12), 0);
        assert_eq!(entries.len(), 11);
        assert_eq!(entries.first().map(|e| e.aid), Some(1));
        assert_eq!(entries.last().map(|e| e.aid), Some(11));
    }

    #[test]
    fn qa_the_local_player_last_in_a_full_party_still_leaves_eleven() {
        let entries = hud_entries(&party_of(12), 12);
        let aids: Vec<u32> = entries.iter().map(|e| e.aid).collect();
        assert_eq!(aids, (1..=11).collect::<Vec<_>>());
    }

    #[test]
    fn qa_offline_wins_over_stored_hp_and_rsw_is_dropped() {
        let mut gone = member(2);
        gone.online = false;
        gone.map = "prt_fild08.gat".to_string();
        let entry = only_entry(gone);
        assert_eq!((entry.hp_fraction, entry.label.as_str()), (None, "Offline"));

        let mut away = member(2);
        away.hp = None;
        away.map = "gef_fild10.rsw".to_string();
        assert_eq!(only_entry(away).label, "gef_fild10");
    }

    #[test]
    fn qa_hp_above_max_is_a_full_bar_not_an_overflow() {
        let mut other = member(2);
        other.hp = Some(150);
        let entry = only_entry(other);
        assert_eq!(entry.hp_fraction, Some(1.0));
        assert_eq!(entry.label, "150/100");
    }

    #[test]
    fn qa_a_short_screen_builds_no_frame_and_takes_no_click() {
        let party = party_of(3);
        let mut character = Character::new();
        let data = DataTable::new();
        let mut state = StateCache::new();
        // First frame ends at 204; 204 + 60 = 264 is the smallest screen that fits it.
        for (screen_h, expect_taken) in [(263.0, false), (264.0, true)] {
            let mut ctx = UiContext::new(800.0, screen_h);
            ctx.mouse_x = IN_FIRST_ENTRY.0;
            ctx.mouse_y = IN_FIRST_ENTRY.1;
            let mut ui = test_frame(&mut ctx, &mut state);
            let mut build_ctx = BuildCtx::test(&mut character, &data);
            build_ctx.party = Some(&party);
            build_ctx.local_aid = LOCAL_AID;
            PartyHudWindow::new().build(&mut ui, &mut build_ctx);
            assert_eq!(ui.any_hovered, expect_taken, "{screen_h}");
            assert_eq!(ui.draw_calls.is_empty(), !expect_taken, "{screen_h}");
        }
    }

    /// A window opened on top of the frames after they are shown keeps the pointer.
    #[test]
    fn qa_a_window_opened_after_the_frames_takes_the_pointer() {
        const COVER: WidgetId = WidgetId(9001);
        let party = party_of(2);
        let mut win = PartyHudWindow::new();
        let mut character = Character::new();
        let data = DataTable::new();
        let mut state = StateCache::new();
        let mut ctx = UiContext::new(800.0, 600.0);
        ctx.mouse_x = IN_FIRST_ENTRY.0;
        ctx.mouse_y = IN_FIRST_ENTRY.1;

        let mut frame = |cover: bool, ctx: &mut UiContext| {
            let mut ui = test_frame(ctx, &mut state);
            let z_order = ui.get_z_order();
            ui.compute_hovered_window(&z_order);
            let mut build_ctx = BuildCtx::test(&mut character, &data);
            build_ctx.party = Some(&party);
            build_ctx.local_aid = LOCAL_AID;
            win.build(&mut ui, &mut build_ctx);
            let taken_by_hud = ui.any_hovered;
            if cover {
                ui.window_fixed(COVER, 300.0, 300.0, 0.0, 0.0);
            }
            taken_by_hud
        };

        assert!(frame(false, &mut ctx));
        frame(true, &mut ctx);
        assert!(!frame(true, &mut ctx));
    }
}
