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
        Self {
            skill_id: 0,
            level: 0,
            mode: SkillMode::Attack,
            interval_secs: 120.0,
            hp_pct: 60,
        }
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
        Self {
            enabled: true,
            buy_when_below: 5,
            hp_buy_target: 100,
            sp_buy_target: 30,
            keep_zeny: 0,
            shop_npc_names: vec!["Tool Dealer".to_string()],
            return_item_ids: vec![602],
        }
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
        Self {
            attack_radius: 10,
            avoid_others_monsters: true,
            target_timeout_secs: 8.0,
            hp_pct: 50,
            sp_pct: 30,
            hp_item_ids: vec![501, 502, 503, 504],
            sp_item_ids: vec![505],
            potion_delay_secs: 0.6,
            sp_reserve_pct: 20,
            skills: Vec::new(),
            restock: RestockSettings::default(),
        }
    }
}
