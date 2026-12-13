use serde::{Deserialize, Serialize};

pub const MAX_SKILL_SLOTS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkillMode {
    Attack,
    SelfBuff,
    SelfHeal,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutoSkillSlot {
    pub skill_id: u32,
    pub level: i16,
    pub mode: SkillMode,
    pub interval_secs: f32,
    pub hp_pct: u8,
}

impl Default for AutoSkillSlot {
    fn default() -> Self {
        todo!()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RestockSettings {
    pub enabled: bool,
    pub buy_when_below: i32,
    pub hp_buy_target: i32,
    pub sp_buy_target: i32,
    pub keep_zeny: i64,
    pub shop_npc_names: Vec<String>,
    pub return_item_ids: Vec<u16>,
}

impl Default for RestockSettings {
    fn default() -> Self {
        todo!()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutoPlaySettings {
    pub attack_radius: i32,
    pub avoid_others_monsters: bool,
    pub target_timeout_secs: f32,
    pub hp_pct: u8,
    pub sp_pct: u8,
    pub hp_item_ids: Vec<u16>,
    pub sp_item_ids: Vec<u16>,
    pub potion_delay_secs: f32,
    pub sp_reserve_pct: u8,
    pub skills: Vec<AutoSkillSlot>,
    pub restock: RestockSettings,
}

impl Default for AutoPlaySettings {
    fn default() -> Self {
        todo!()
    }
}
