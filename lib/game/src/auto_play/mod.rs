mod restock;
mod settings;
#[cfg(test)]
mod tests;

use models::enums::skill::SkillTargetType;
use models::enums::skill_enums::SkillEnum;
use restock::{
    AWAIT_SECS, CONTACT_RANGE, RETURN_WAIT_SECS, Restock, SEARCH_SECS, chebyshev, first_stack,
    nearest_shop_npc, plan_purchase, potion_count,
};
pub use settings::{AutoPlaySettings, AutoSkillSlot, MAX_SKILL_SLOTS, RestockSettings, SkillMode};
use std::collections::HashSet;

pub const DECISION_INTERVAL_SECS: f32 = 0.2;

const EPS: f32 = 1e-3;
const BLACKLIST_SECS: f32 = 30.0;
const ANCHOR_RETURN_DIST: i32 = 3;
const SKILL_SEND_GAP_SECS: f32 = 1.0;
const MOVE_RESEND_SECS: f32 = 1.0;
const MSG_DEAD: &str = "Nhân vật đã trọng thương, auto dừng";
const MSG_MAP: &str = "Đổi bản đồ, auto dừng";
const MSG_MANUAL: &str = "Auto tắt do thao tác tay";
const MSG_NO_SHOP: &str = "Hết thuốc, không tìm thấy NPC bán thuốc";
const MSG_BOUGHT_OFF_MAP: &str = "Đã mua thuốc. Auto dừng (chưa hỗ trợ tự quay lại bãi)";
const MSG_NOTHING_TO_BUY: &str = "Không mua được thuốc (shop không có thuốc hoặc hết zeny)";
const MSG_BUY_FAILED: &str = "Mua thuốc thất bại";
const MSG_NO_DEAL: &str = "NPC không mở cửa hàng, bỏ qua mua thuốc";
const MSG_NO_LIST: &str = "Cửa hàng không phản hồi, bỏ qua mua thuốc";
const MSG_NO_RESULT: &str = "Mua thuốc quá thời gian chờ";
const MSG_NO_RETURN: &str = "Không quay về được thị trấn, bỏ qua mua thuốc";
const MSG_NPC_LOST: &str = "Không tìm thấy NPC bán thuốc ở thị trấn";

#[derive(Clone, Debug, PartialEq)]
pub enum AutoAction {
    Attack {
        target: u32,
    },
    UseItem {
        index: u16,
    },
    SkillOnTarget {
        skill: SkillEnum,
        level: i16,
        target: u32,
    },
    SkillOnSelf {
        skill: SkillEnum,
        level: i16,
    },
    MoveTo {
        x: i32,
        y: i32,
    },
    ContactNpc {
        npc_id: u32,
    },
    SelectBuy {
        npc_id: u32,
    },
    Buy {
        items: Vec<(i16, u16)>,
    },
    CloseShop,
    Notify {
        message: String,
    },
    Stopped,
}

#[derive(Clone, Debug, Default)]
pub struct AutoMonster {
    pub gid: u32,
    pub x: i32,
    pub y: i32,
    pub alive: bool,
    pub is_pet: bool,
    pub target_gid: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct AutoNpc {
    pub gid: u32,
    pub name: String,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug)]
pub struct AutoSkill {
    pub skill: SkillEnum,
    pub level: i16,
    pub sp_cost: i32,
    pub target_type: SkillTargetType,
    pub ready: bool,
}

#[derive(Clone, Debug, Default)]
pub struct AutoView {
    pub player_gid: u32,
    pub cell: (i32, i32),
    pub map: String,
    pub dead: bool,
    pub casting: bool,
    pub hp: u32,
    pub max_hp: u32,
    pub sp: u32,
    pub max_sp: u32,
    pub zeny: i64,
    pub inventory: Vec<(u16, u16, i32)>,
    pub skills: Vec<AutoSkill>,
    pub monsters: Vec<AutoMonster>,
    pub players: HashSet<u32>,
    pub npcs: Vec<AutoNpc>,
    pub current_attack_target: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
struct Target {
    gid: u32,
    since: f32,
}

#[derive(Default)]
pub struct AutoPlay {
    settings: AutoPlaySettings,
    enabled: bool,
    restock: Restock,
    restock_off: bool,
    shop_blocked: Option<(i32, i32)>,
    anchor: (i32, i32),
    anchor_map: String,
    current_map: String,
    last_decision: Option<f32>,
    target: Option<Target>,
    last_hit: Option<(u32, f32)>,
    blacklist: Vec<(u32, f32)>,
    last_hp_potion: Option<f32>,
    last_sp_potion: Option<f32>,
    last_skill_send: Option<f32>,
    buff_casts: Vec<(u32, f32)>,
    last_move: Option<((i32, i32), f32)>,
}

fn elapsed(last: Option<f32>, now: f32, gap: f32) -> bool {
    last.is_none_or(|at| now - at + EPS >= gap)
}

fn below_pct(current: u32, max: u32, pct: u8) -> bool {
    max > 0 && u64::from(current) * 100 < u64::from(pct) * u64::from(max)
}

impl AutoPlay {
    pub fn new(settings: AutoPlaySettings) -> Self {
        Self {
            settings,
            ..Self::default()
        }
    }

    pub fn settings(&self) -> &AutoPlaySettings {
        &self.settings
    }

    pub fn set_settings(&mut self, settings: AutoPlaySettings) {
        self.settings = settings;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, on: bool, view: &AutoView) -> Vec<AutoAction> {
        let was_enabled = self.enabled;
        let settings = std::mem::take(&mut self.settings);
        *self = Self {
            settings,
            enabled: on,
            anchor: view.cell,
            anchor_map: view.map.clone(),
            current_map: view.map.clone(),
            ..Self::default()
        };
        if was_enabled && !on {
            vec![AutoAction::Stopped]
        } else {
            Vec::new()
        }
    }

    pub fn tick(&mut self, view: &AutoView, now: f32) -> Vec<AutoAction> {
        if !self.enabled || view.dead {
            return Vec::new();
        }
        if !elapsed(self.last_decision, now, DECISION_INTERVAL_SECS) {
            return Vec::new();
        }
        self.last_decision = Some(now);
        self.current_map = view.map.clone();

        let mut actions = Vec::new();
        self.check_restock_timeout(now, &mut actions);
        if !self.enabled {
            return actions;
        }
        self.use_potions(view, now, &mut actions);
        if view.casting || self.restock.is_waiting() {
            return actions;
        }
        if self.run_restock(view, now, &mut actions) {
            return actions;
        }
        self.fight(view, now, &mut actions);
        actions
    }

    pub fn on_map_changed(&mut self, map: &str) -> Vec<AutoAction> {
        if !self.enabled {
            return Vec::new();
        }
        if matches!(self.restock, Restock::ReturnWait { .. }) {
            self.restock = Restock::Searching { until: None };
            self.current_map = map.to_string();
            self.last_decision = None;
            return Vec::new();
        }
        if map == self.current_map {
            return Vec::new();
        }
        let mut actions = Vec::new();
        self.stop(Some(MSG_MAP), &mut actions);
        actions
    }

    pub fn on_player_dead(&mut self) -> Vec<AutoAction> {
        self.stop_if_enabled(MSG_DEAD)
    }

    pub fn stop_by_manual_input(&mut self) -> Vec<AutoAction> {
        self.stop_if_enabled(MSG_MANUAL)
    }

    pub fn note_hit(&mut self, target_gid: u32, now: f32) {
        self.last_hit = Some((target_gid, now));
    }

    pub fn on_deal_type_select(&mut self, npc_id: u32, now: f32) -> Option<Vec<AutoAction>> {
        if !self.enabled || !matches!(self.restock, Restock::AwaitDeal { .. }) {
            return None;
        }
        self.restock = Restock::AwaitList {
            until: now + AWAIT_SECS,
        };
        Some(vec![AutoAction::SelectBuy { npc_id }])
    }

    pub fn on_buy_list(
        &mut self,
        _npc_id: u32,
        items: &[(u16, i32, i32, u8)],
        view: &AutoView,
        now: f32,
    ) -> Option<Vec<AutoAction>> {
        if !self.enabled || !matches!(self.restock, Restock::AwaitList { .. }) {
            return None;
        }
        let purchase = plan_purchase(&self.settings, view, items);
        let mut actions = Vec::new();
        if purchase.is_empty() {
            self.fail_restock(MSG_NOTHING_TO_BUY, true, &mut actions);
        } else {
            self.restock = Restock::AwaitResult {
                until: now + AWAIT_SECS,
            };
            actions.push(AutoAction::Buy { items: purchase });
        }
        Some(actions)
    }

    pub fn on_buy_result(&mut self, result: u8, _now: f32) -> Option<Vec<AutoAction>> {
        if !self.enabled || !matches!(self.restock, Restock::AwaitResult { .. }) {
            return None;
        }
        let mut actions = Vec::new();
        if result != 0 {
            self.fail_restock(MSG_BUY_FAILED, true, &mut actions);
        } else if self.current_map == self.anchor_map {
            self.restock = Restock::Idle;
            actions.push(AutoAction::CloseShop);
        } else {
            actions.push(AutoAction::CloseShop);
            self.stop(Some(MSG_BOUGHT_OFF_MAP), &mut actions);
        }
        Some(actions)
    }

    fn stop_if_enabled(&mut self, message: &str) -> Vec<AutoAction> {
        let mut actions = Vec::new();
        if self.enabled {
            self.stop(Some(message), &mut actions);
        }
        actions
    }

    fn stop(&mut self, message: Option<&str>, actions: &mut Vec<AutoAction>) {
        self.enabled = false;
        self.restock = Restock::Idle;
        self.target = None;
        if let Some(message) = message {
            actions.push(notify(message));
        }
        actions.push(AutoAction::Stopped);
    }

    fn fail_restock(&mut self, message: &str, close_shop: bool, actions: &mut Vec<AutoAction>) {
        self.restock = Restock::Idle;
        if close_shop {
            actions.push(AutoAction::CloseShop);
        }
        if self.current_map == self.anchor_map {
            self.restock_off = true;
            actions.push(notify(message));
        } else {
            self.stop(Some(message), actions);
        }
    }

    fn check_restock_timeout(&mut self, now: f32, actions: &mut Vec<AutoAction>) {
        let due = |until: f32| now + EPS >= until;
        match self.restock {
            Restock::AwaitDeal { until } if due(until) => {
                self.fail_restock(MSG_NO_DEAL, false, actions)
            }
            Restock::AwaitList { until } if due(until) => {
                self.fail_restock(MSG_NO_LIST, true, actions)
            }
            Restock::AwaitResult { until } if due(until) => {
                self.fail_restock(MSG_NO_RESULT, true, actions)
            }
            Restock::ReturnWait { until } if due(until) => {
                self.fail_restock(MSG_NO_RETURN, false, actions)
            }
            Restock::Searching { until: Some(until) } if due(until) => {
                self.fail_restock(MSG_NPC_LOST, false, actions)
            }
            _ => {}
        }
    }

    fn use_potions(&mut self, view: &AutoView, now: f32, actions: &mut Vec<AutoAction>) {
        let delay = self.settings.potion_delay_secs;
        let healed = !view.casting && self.try_self_heal(view, now, actions);
        if !healed
            && below_pct(view.hp, view.max_hp, self.settings.hp_pct)
            && elapsed(self.last_hp_potion, now, delay)
            && let Some(index) = first_stack(&view.inventory, &self.settings.hp_item_ids)
        {
            actions.push(AutoAction::UseItem { index });
            self.last_hp_potion = Some(now);
        }
        if below_pct(view.sp, view.max_sp, self.settings.sp_pct)
            && elapsed(self.last_sp_potion, now, delay)
            && let Some(index) = first_stack(&view.inventory, &self.settings.sp_item_ids)
        {
            actions.push(AutoAction::UseItem { index });
            self.last_sp_potion = Some(now);
        }
    }

    fn try_self_heal(&mut self, view: &AutoView, now: f32, actions: &mut Vec<AutoAction>) -> bool {
        let slots = self.settings.skills.clone();
        for slot in slots.iter().filter(|s| s.mode == SkillMode::SelfHeal) {
            if below_pct(view.hp, view.max_hp, slot.hp_pct)
                && let Some(action) = self.cast(view, now, slot, None)
            {
                actions.push(action);
                return true;
            }
        }
        false
    }

    fn cast(
        &mut self,
        view: &AutoView,
        now: f32,
        slot: &AutoSkillSlot,
        target: Option<u32>,
    ) -> Option<AutoAction> {
        let learned = view
            .skills
            .iter()
            .find(|s| s.skill.id() == slot.skill_id && s.level > 0 && s.ready)?;
        if !elapsed(self.last_skill_send, now, SKILL_SEND_GAP_SECS) {
            return None;
        }
        let remaining = i64::from(view.sp) - i64::from(learned.sp_cost);
        if remaining < 0
            || remaining * 100 < i64::from(self.settings.sp_reserve_pct) * i64::from(view.max_sp)
        {
            return None;
        }
        let level = if slot.level <= 0 {
            learned.level
        } else {
            slot.level.min(learned.level)
        };
        self.last_skill_send = Some(now);
        Some(match target {
            Some(target) => AutoAction::SkillOnTarget {
                skill: learned.skill,
                level,
                target,
            },
            None => AutoAction::SkillOnSelf {
                skill: learned.skill,
                level,
            },
        })
    }

    fn restock_wanted(&mut self, view: &AutoView) -> bool {
        if !self.settings.restock.enabled || self.restock_off {
            return false;
        }
        let hp = potion_count(&view.inventory, &self.settings.hp_item_ids);
        let sp = potion_count(&view.inventory, &self.settings.sp_item_ids);
        if let Some((blocked_hp, blocked_sp)) = self.shop_blocked {
            if hp <= blocked_hp && sp <= blocked_sp {
                return false;
            }
            self.shop_blocked = None;
        }
        let below = self.settings.restock.buy_when_below;
        hp <= below || (!self.settings.sp_item_ids.is_empty() && sp <= below)
    }

    fn run_restock(&mut self, view: &AutoView, now: f32, actions: &mut Vec<AutoAction>) -> bool {
        if let Restock::Searching { until } = self.restock {
            self.restock = Restock::Searching {
                until: Some(until.unwrap_or(now + SEARCH_SECS)),
            };
            self.approach_shop(view, now, actions);
            return true;
        }
        if !self.restock_wanted(view) {
            return false;
        }
        if nearest_shop_npc(&self.settings, view).is_some() {
            self.approach_shop(view, now, actions);
            return true;
        }
        let return_items = &self.settings.restock.return_item_ids;
        if let Some(index) = first_stack(&view.inventory, return_items) {
            actions.push(AutoAction::UseItem { index });
            self.restock = Restock::ReturnWait {
                until: now + RETURN_WAIT_SECS,
            };
            return true;
        }
        self.shop_blocked = Some((
            potion_count(&view.inventory, &self.settings.hp_item_ids),
            potion_count(&view.inventory, &self.settings.sp_item_ids),
        ));
        actions.push(notify(MSG_NO_SHOP));
        false
    }

    fn approach_shop(&mut self, view: &AutoView, now: f32, actions: &mut Vec<AutoAction>) {
        let Some(npc) = nearest_shop_npc(&self.settings, view) else {
            return;
        };
        let (gid, spot) = (npc.gid, (npc.x, npc.y));
        if chebyshev(view.cell, spot) <= CONTACT_RANGE {
            actions.push(AutoAction::ContactNpc { npc_id: gid });
            self.restock = Restock::AwaitDeal {
                until: now + AWAIT_SECS,
            };
        } else {
            self.move_to(spot, now, actions);
        }
    }

    fn move_to(&mut self, spot: (i32, i32), now: f32, actions: &mut Vec<AutoAction>) {
        let repeated = self
            .last_move
            .is_some_and(|(last, at)| last == spot && now - at + EPS < MOVE_RESEND_SECS);
        if !repeated {
            actions.push(AutoAction::MoveTo {
                x: spot.0,
                y: spot.1,
            });
            self.last_move = Some((spot, now));
        }
    }

    fn fight(&mut self, view: &AutoView, now: f32, actions: &mut Vec<AutoAction>) {
        let slots = self.settings.skills.clone();
        for slot in slots.iter().filter(|s| s.mode == SkillMode::SelfBuff) {
            let due = self
                .buff_casts
                .iter()
                .find(|(id, _)| *id == slot.skill_id)
                .is_none_or(|(_, at)| now - at + EPS >= slot.interval_secs);
            if due && let Some(action) = self.cast(view, now, slot, None) {
                self.buff_casts.retain(|(id, _)| *id != slot.skill_id);
                self.buff_casts.push((slot.skill_id, now));
                actions.push(action);
                break;
            }
        }

        match self.select_target(view, now) {
            Some(gid) => {
                for slot in slots.iter().filter(|s| s.mode == SkillMode::Attack) {
                    if let Some(action) = self.cast(view, now, slot, Some(gid)) {
                        actions.push(action);
                        return;
                    }
                }
                if view.current_attack_target != Some(gid) {
                    actions.push(AutoAction::Attack { target: gid });
                }
            }
            None => {
                if chebyshev(view.cell, self.anchor) > ANCHOR_RETURN_DIST {
                    let anchor = self.anchor;
                    self.move_to(anchor, now, actions);
                }
            }
        }
    }

    fn select_target(&mut self, view: &AutoView, now: f32) -> Option<u32> {
        self.blacklist.retain(|&(_, until)| until > now);
        if let Some(target) = self.target {
            let last_hit = match self.last_hit {
                Some((gid, at)) if gid == target.gid => at.max(target.since),
                _ => target.since,
            };
            if now - last_hit + EPS >= self.settings.target_timeout_secs {
                self.blacklist.push((target.gid, now + BLACKLIST_SECS));
                self.target = None;
            }
        }

        let candidates: Vec<&AutoMonster> = view
            .monsters
            .iter()
            .filter(|m| {
                m.alive
                    && !m.is_pet
                    && chebyshev((m.x, m.y), self.anchor) <= self.settings.attack_radius
                    && !self.blacklist.iter().any(|&(gid, _)| gid == m.gid)
                    && !(self.settings.avoid_others_monsters && self.engaged_by_other(view, m))
            })
            .collect();

        if let Some(target) = self.target {
            if candidates.iter().any(|m| m.gid == target.gid) {
                return Some(target.gid);
            }
            self.target = None;
        }
        let best = candidates.into_iter().min_by_key(|m| {
            (
                m.target_gid != Some(view.player_gid),
                chebyshev(view.cell, (m.x, m.y)),
                m.gid,
            )
        })?;
        let gid = best.gid;
        self.target = Some(Target { gid, since: now });
        Some(gid)
    }

    fn engaged_by_other(&self, view: &AutoView, monster: &AutoMonster) -> bool {
        monster
            .target_gid
            .is_some_and(|gid| gid != view.player_gid && view.players.contains(&gid))
    }
}

fn notify(message: &str) -> AutoAction {
    AutoAction::Notify {
        message: message.to_string(),
    }
}
