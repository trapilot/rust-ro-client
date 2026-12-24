use crate::character::Character;
use crate::entity_collection::EntityCollection;
use crate::sprite_path::weapon_view_id_to_type;

pub struct LookChangeOutcome {
    pub key: u32,
    pub is_player: bool,
    pub job_changed: Option<u16>,
}

pub fn apply_look_change(
    entities: &mut EntityCollection,
    character: &mut Character,
    wire_gid: u32,
    sprite_type: u8,
    value: u16,
    value2: u16,
) -> Option<LookChangeOutcome> {
    let key = entities.resolve_key(wire_gid);
    let is_player = entities.is_player(key);
    entities.get(key)?;

    let own_hands = if is_player {
        match sprite_type {
            2 => character.hand_look = (value, value2),
            8 => character.hand_look.1 = value,
            _ => {}
        }
        matches!(sprite_type, 2 | 8).then(|| character.resolve_hand_look())
    } else {
        None
    };

    let entity = entities.get_mut(key)?;
    let job_changed =
        (is_player && sprite_type == 0 && entity.job != value && entity.job != 0).then_some(value);
    if let Some((weapon, shield)) = own_hands {
        entity.weapon = weapon;
        entity.weapon_look = character.hand_look.0;
        entity.shield = shield;
    } else if sprite_type == 2 {
        entity.weapon = weapon_view_id_to_type(value);
        entity.weapon_look = value;
        entity.shield = value2;
    } else {
        entity.apply_sprite_change(sprite_type, value);
    }

    Some(LookChangeOutcome {
        key,
        is_player,
        job_changed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::Entity;
    use crate::inventory::EquipmentItemData;
    use crate::sprite_path::WeaponType;

    const ACCOUNT_ID: u32 = 2_000_000;
    const CHAR_ID: u32 = 150_000;

    fn world_with_player(weapon_view: u16) -> (EntityCollection, Character) {
        let mut entities = EntityCollection::new();
        entities.insert(Entity::new_player(
            ACCOUNT_ID,
            1,
            0,
            1,
            0,
            weapon_view,
            0,
            0,
            0,
            0,
            10,
            10,
            0,
        ));
        entities.set_player_id(ACCOUNT_ID);
        entities.set_player_wire_id(CHAR_ID);
        (entities, Character::new())
    }

    fn insert_other_player(entities: &mut EntityCollection, gid: u32) {
        entities.insert(Entity::new_player(
            gid, 1, 0, 1, 0, 0, 0, 0, 0, 0, 12, 12, 0,
        ));
    }

    fn equip_left_hand_dagger(character: &mut Character) {
        let data = crate::data_table::DataTable::default();
        let left_dagger = vec![EquipmentItemData {
            index: 2,
            item_id: 1202,
            item_type: 5,
            is_identified: true,
            location: 32,
            wear_state: 32,
            is_damaged: false,
            refining_level: 0,
            slot: [0; 4],
        }];
        character.inventory.apply_equipment_items(left_dagger, &data);
    }

    #[test]
    fn look_change_weapon_by_char_id_updates_own_entity() {
        let (mut entities, mut character) = world_with_player(0);

        let outcome = apply_look_change(&mut entities, &mut character, CHAR_ID, 2, 1, 0).unwrap();

        assert_eq!(outcome.key, ACCOUNT_ID);
        assert!(outcome.is_player);
        let entity = entities.get(ACCOUNT_ID).unwrap();
        assert_eq!(entity.weapon, Some(WeaponType::Dagger));
        assert_eq!(entity.weapon_look, 1);
        assert_eq!(character.hand_look, (1, 0));
    }

    #[test]
    fn look_change_weapon_by_account_id_updates_own_entity() {
        let (mut entities, mut character) = world_with_player(0);

        let outcome =
            apply_look_change(&mut entities, &mut character, ACCOUNT_ID, 2, 1, 0).unwrap();

        assert_eq!(outcome.key, ACCOUNT_ID);
        assert!(outcome.is_player);
        let entity = entities.get(ACCOUNT_ID).unwrap();
        assert_eq!(entity.weapon, Some(WeaponType::Dagger));
        assert_eq!(entity.weapon_look, 1);
        assert_eq!(character.hand_look, (1, 0));
    }

    #[test]
    fn look_change_weapon_takeoff_clears_weapon() {
        let (mut entities, mut character) = world_with_player(1);
        character.hand_look = (1, 0);
        assert_eq!(
            entities.get(ACCOUNT_ID).unwrap().weapon,
            Some(WeaponType::Dagger)
        );

        apply_look_change(&mut entities, &mut character, CHAR_ID, 2, 0, 0).unwrap();

        let entity = entities.get(ACCOUNT_ID).unwrap();
        assert_eq!(entity.weapon, None);
        assert_eq!(entity.weapon_look, 0);
    }

    #[test]
    fn look_change_shield_keeps_weapon_for_own_player() {
        let (mut entities, mut character) = world_with_player(1);
        character.hand_look = (1, 0);

        apply_look_change(&mut entities, &mut character, CHAR_ID, 8, 2101, 0).unwrap();

        assert_eq!(character.hand_look, (1, 2101));
        let entity = entities.get(ACCOUNT_ID).unwrap();
        assert_eq!(entity.shield, 2101);
        assert_eq!(entity.weapon, Some(WeaponType::Dagger));
    }

    #[test]
    fn look_change_dual_wield_resolves_combined_type() {
        let (mut entities, mut character) = world_with_player(0);
        equip_left_hand_dagger(&mut character);

        apply_look_change(&mut entities, &mut character, CHAR_ID, 2, 1, 1).unwrap();

        let entity = entities.get(ACCOUNT_ID).unwrap();
        assert_eq!(entity.weapon, Some(WeaponType::DoubleDd));
        assert_eq!(entity.shield, 0);
    }

    #[test]
    fn look_change_other_player_does_not_touch_own_hand_look() {
        let (mut entities, mut character) = world_with_player(1);
        character.hand_look = (1, 0);
        insert_other_player(&mut entities, 82_322);

        let outcome = apply_look_change(&mut entities, &mut character, 82_322, 2, 2, 2101).unwrap();

        assert_eq!(outcome.key, 82_322);
        assert!(!outcome.is_player);
        let other = entities.get(82_322).unwrap();
        assert_eq!(other.weapon, Some(WeaponType::Sword1H));
        assert_eq!(other.shield, 2101);
        assert_eq!(character.hand_look, (1, 0));
    }

    #[test]
    fn look_change_unknown_gid_is_ignored() {
        let (mut entities, mut character) = world_with_player(1);
        character.hand_look = (1, 0);

        let outcome = apply_look_change(&mut entities, &mut character, 999_999, 2, 2, 2101);

        assert!(outcome.is_none());
        assert_eq!(character.hand_look, (1, 0));
        assert_eq!(
            entities.get(ACCOUNT_ID).unwrap().weapon,
            Some(WeaponType::Dagger)
        );
    }

    #[test]
    fn look_change_headgear_by_char_id_updates_own_entity() {
        let (mut entities, mut character) = world_with_player(0);

        let outcome = apply_look_change(&mut entities, &mut character, CHAR_ID, 4, 17, 0).unwrap();

        assert_eq!(outcome.key, ACCOUNT_ID);
        assert_eq!(entities.get(ACCOUNT_ID).unwrap().head_top, 17);
    }

    #[test]
    fn look_change_reports_own_job_change() {
        let (mut entities, mut character) = world_with_player(0);

        let outcome = apply_look_change(&mut entities, &mut character, CHAR_ID, 0, 7, 0).unwrap();
        assert_eq!(outcome.job_changed, Some(7));
        assert_eq!(entities.get(ACCOUNT_ID).unwrap().job, 7);

        entities.get_mut(ACCOUNT_ID).unwrap().job = 0;
        let outcome = apply_look_change(&mut entities, &mut character, CHAR_ID, 0, 9, 0).unwrap();
        assert_eq!(outcome.job_changed, None);
    }
}
