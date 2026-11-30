use crate::{BuildCtx, InGameWindow, Window};
use ragnarok_game::event::GameEvent;
use ragnarok_game::party::Party;
use ragnarok_ui::frame::{UiFrame, WidgetId};

pub const PARTY_HUD_WINDOW_ID: WidgetId = WidgetId(6200);

#[derive(Debug, Clone, PartialEq)]
pub struct PartyHudEntry {
    pub aid: u32,
    pub name: String,
    pub leader: bool,
    pub online: bool,
    pub hp_fraction: Option<f32>,
    pub label: String,
}

pub fn hud_entries(_party: &Party, _local_aid: u32) -> Vec<PartyHudEntry> {
    todo!()
}

fn visible_count(_entries: usize, _screen_h: f32) -> usize {
    todo!()
}

fn name_line(_entry: &PartyHudEntry) -> (String, [f32; 4]) {
    todo!()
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
    fn build(&mut self, _ui: &mut UiFrame, _ctx: &mut BuildCtx) -> Vec<GameEvent> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helper::jx1_hud::{TEXT, TEXT_GOLD};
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
}
