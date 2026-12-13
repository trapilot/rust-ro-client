mod restock;
mod settings;
#[cfg(test)]
mod tests;

use models::enums::skill::SkillTargetType;
use models::enums::skill_enums::SkillEnum;
use restock::Restock;
pub use settings::{AutoPlaySettings, AutoSkillSlot, MAX_SKILL_SLOTS, RestockSettings, SkillMode};
use std::collections::HashSet;

pub const DECISION_INTERVAL_SECS: f32 = 0.2;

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

pub struct AutoPlay {
    settings: AutoPlaySettings,
    enabled: bool,
    restock: Restock,
}

impl AutoPlay {
    pub fn new(settings: AutoPlaySettings) -> Self {
        Self {
            settings,
            enabled: false,
            restock: Restock::default(),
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
        let _ = (on, view);
        todo!()
    }

    pub fn tick(&mut self, view: &AutoView, now: f32) -> Vec<AutoAction> {
        let _ = (view, now);
        todo!()
    }

    pub fn on_map_changed(&mut self, map: &str) -> Vec<AutoAction> {
        let _ = map;
        todo!()
    }

    pub fn on_player_dead(&mut self) -> Vec<AutoAction> {
        todo!()
    }

    pub fn note_hit(&mut self, target_gid: u32, now: f32) {
        let _ = (target_gid, now);
        todo!()
    }

    pub fn on_deal_type_select(&mut self, npc_id: u32, now: f32) -> Option<Vec<AutoAction>> {
        let _ = (npc_id, now);
        todo!()
    }

    pub fn on_buy_list(
        &mut self,
        npc_id: u32,
        items: &[(u16, i32, i32, u8)],
        view: &AutoView,
        now: f32,
    ) -> Option<Vec<AutoAction>> {
        let _ = (npc_id, items, view, now);
        todo!()
    }

    pub fn on_buy_result(&mut self, result: u8, now: f32) -> Option<Vec<AutoAction>> {
        let _ = (result, now);
        todo!()
    }

    pub fn stop_by_manual_input(&mut self) -> Vec<AutoAction> {
        todo!()
    }
}
