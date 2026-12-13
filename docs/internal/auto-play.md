# Auto play ("Tự động")

Client-only auto-hunt, built on existing packets. No server or packet change.

## Layout

- `lib/game/src/auto_play/` is pure logic (no `network`, no `packets`): `AutoPlay::tick(&AutoView, now)` returns `Vec<AutoAction>` every `DECISION_INTERVAL_SECS` (0.2 s).
- `client/src/game_updates/auto_play.rs` builds the `AutoView` snapshot from `GameState` and maps each `AutoAction` onto the existing paths (`begin_attack`, `pending_casts`, `build_use_item_packet`, NPC contact and shop packets).
- `client/src/events/mod.rs` offers `NpcDealTypeSelect`, `NpcShopBuyList` and `NpcShopBuyResult` to `AutoPlay` first; `Some(actions)` means auto handled it and the shop UI stays closed.
- Window `AutoPlayWindow` (Alt+X, `HotkeyAction::ToggleAutoPlay`) emits `AutoPlaySetEnabled` and `AutoPlayUpdateSettings`; `handle_ui_events` stores the settings in `config.custom.auto_play` and saves `config.json`. The enabled flag is never saved: auto is off after every login.

## Flow per decision

1. Restock timeouts, then potions (HP/SP, strict `<` threshold, independent delay; a SelfHeal slot casts before the HP potion).
2. While casting, only potions run.
3. Restock (below), otherwise fight: due SelfBuff, first ready Attack skill, else basic attack on the target.
4. Target: alive non-pet monster within `attack_radius` (Chebyshev) of the anchor cell, monsters hitting the player first, then nearest. A target with no hit for `target_timeout_secs` is blacklisted for 30 s. No target and more than 3 cells from the anchor: walk back.

## Restock

Starts when total HP potions (or SP potions, if that list is non-empty) are at or below `restock.buy_when_below`. Walk to a visible shop NPC (name in `shop_npc_names`), contact it, select Buy, buy up to the targets within zeny minus `keep_zeny`, close the shop. Each wait is 5 s. Without a visible NPC it uses a `return_item_ids` item and searches the new map for 5 s. With neither, it warns once and keeps fighting until the potion count rises or auto is re-enabled. A failed restock on the anchor map continues fighting with restock off until auto is re-enabled.

## Stops

Death, a map change while farming, and a manual click-to-move turn auto off with a chat notice.

## v1 limits

- After buying on another map auto stops; it does not walk back to the spot.
- No pickup, no ground skills, no party or weight handling.
- Anchor is the cell where auto was enabled.
