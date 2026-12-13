use super::{AutoNpc, AutoPlaySettings, AutoView};

pub(super) const AWAIT_SECS: f32 = 5.0;
pub(super) const RETURN_WAIT_SECS: f32 = 10.0;
pub(super) const SEARCH_SECS: f32 = 5.0;
pub(super) const CONTACT_RANGE: i32 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Restock {
    #[default]
    Idle,
    AwaitDeal {
        until: f32,
    },
    AwaitList {
        until: f32,
    },
    AwaitResult {
        until: f32,
    },
    ReturnWait {
        until: f32,
    },
    Searching {
        until: Option<f32>,
    },
}

impl Restock {
    pub(super) fn is_waiting(&self) -> bool {
        matches!(
            self,
            Restock::AwaitDeal { .. }
                | Restock::AwaitList { .. }
                | Restock::AwaitResult { .. }
                | Restock::ReturnWait { .. }
        )
    }
}

pub(super) fn chebyshev(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

pub(super) fn potion_count(inventory: &[(u16, u16, i32)], ids: &[u16]) -> i32 {
    inventory
        .iter()
        .filter(|(_, item_id, _)| ids.contains(item_id))
        .map(|(_, _, count)| *count)
        .sum()
}

pub(super) fn first_stack(inventory: &[(u16, u16, i32)], ids: &[u16]) -> Option<u16> {
    ids.iter().find_map(|id| {
        inventory
            .iter()
            .find(|(_, item_id, count)| item_id == id && *count > 0)
            .map(|(index, _, _)| *index)
    })
}

pub(super) fn nearest_shop_npc<'a>(
    settings: &AutoPlaySettings,
    view: &'a AutoView,
) -> Option<&'a AutoNpc> {
    view.npcs
        .iter()
        .filter(|npc| {
            let base = npc
                .name
                .split('#')
                .next()
                .unwrap_or(&npc.name)
                .to_lowercase();
            settings
                .restock
                .shop_npc_names
                .iter()
                .any(|wanted| base.contains(&wanted.to_lowercase()))
        })
        .min_by_key(|npc| (chebyshev(view.cell, (npc.x, npc.y)), npc.gid))
}

pub(super) fn plan_purchase(
    settings: &AutoPlaySettings,
    view: &AutoView,
    shop: &[(u16, i32, i32, u8)],
) -> Vec<(i16, u16)> {
    let mut budget = (view.zeny - settings.restock.keep_zeny).max(0);
    let mut items = Vec::new();
    let wants = [
        (&settings.hp_item_ids, settings.restock.hp_buy_target),
        (&settings.sp_item_ids, settings.restock.sp_buy_target),
    ];
    for (ids, target) in wants {
        let Some(&(item_id, price, discounted, _)) = ids
            .iter()
            .find_map(|id| shop.iter().find(|(shop_id, ..)| shop_id == id))
        else {
            continue;
        };
        let unit = i64::from(if discounted > 0 { discounted } else { price });
        if unit <= 0 {
            continue;
        }
        let need = i64::from((target - potion_count(&view.inventory, ids)).max(0));
        let count = need.min(budget / unit).min(i64::from(i16::MAX));
        if count > 0 {
            budget -= count * unit;
            items.push((count as i16, item_id));
        }
    }
    items
}
