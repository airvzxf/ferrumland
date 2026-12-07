use super::*;
use common::{
    comp::{
        inventory::slot::{ArmorSlot, EquipSlot},
        item::{MaterialStatManifest, tool::AbilityMap},
    },
    resources::Time,
};

const BRONZE_CHEST: &str = "common.items.armor.mail.bronze.chest";
const ORICHALCUM_CHEST: &str = "common.items.armor.mail.orichalcum.chest";
const BRONZE_HEAD: &str = "common.items.armor.mail.bronze.head";

fn damaged(asset: &str, points: u32) -> Item {
    let ability_map = &AbilityMap::load().read();
    let msm = &MaterialStatManifest::load().read();
    let mut item = Item::new_from_asset_expect(asset);
    for _ in 0..points {
        item.increment_damage(ability_map, msm);
    }
    item
}

fn equipped(items: Vec<(ArmorSlot, Item)>) -> Inventory {
    let mut inv = Inventory::with_empty();
    for (slot, item) in items {
        inv.replace_loadout_item(EquipSlot::Armor(slot), Some(item), Time(0.0));
    }
    inv
}

#[test]
fn twelve_points_follow_the_decided_steps() {
    assert_eq!(step(12, 12), None);
    assert_eq!(step(7, 12), None);
    assert_eq!(step(6, 12), Some(0));
    assert_eq!(step(4, 12), Some(0));
    assert_eq!(step(3, 12), Some(1));
    assert_eq!(step(2, 12), Some(2));
    assert_eq!(step(1, 12), Some(3));
    assert_eq!(step(0, 12), Some(3));
}

#[test]
fn steps_scale_with_the_maximum() {
    assert_eq!(step(13, 24), None);
    assert_eq!(step(12, 24), Some(0));
    assert_eq!(step(6, 24), Some(1));
    assert_eq!(step(4, 24), Some(2));
    assert_eq!(step(2, 24), Some(3));

    assert_eq!(step(14, 27), None);
    assert_eq!(step(13, 27), Some(0));
    assert_eq!(step(7, 27), Some(0));
    assert_eq!(step(6, 27), Some(1));
    assert_eq!(step(4, 27), Some(2));
    assert_eq!(step(2, 27), Some(3));
}

#[test]
fn red_starts_where_stats_decay() {
    use common::comp::inventory::durability_tier::{MAX_BY_TIER, decay_threshold};
    for max in MAX_BY_TIER {
        let remaining_at_decay = max - decay_threshold(max);
        assert_eq!(step(remaining_at_decay, max), Some(1), "max {max}");
        assert_eq!(step(remaining_at_decay + 1, max), Some(0), "max {max}");
    }
}

#[test]
fn colours_get_redder() {
    for pair in STEPS.windows(2) {
        let (Color::Rgba(_, g0, _, _), Color::Rgba(_, g1, _, _)) = (pair[0].1, pair[1].1) else {
            panic!("steps must be RGBA");
        };
        assert!(g1 < g0);
    }
}

#[test]
fn items_use_their_own_maximum() {
    assert_eq!(item_tint(&damaged(BRONZE_CHEST, 5)), None);
    assert_eq!(item_tint(&damaged(BRONZE_CHEST, 6)), Some(STEPS[0].1));
    assert_eq!(item_tint(&damaged(ORICHALCUM_CHEST, 6)), None);
    assert_eq!(item_tint(&damaged(ORICHALCUM_CHEST, 21)), Some(STEPS[1].1));
    assert_eq!(
        item_tint(&Item::new_from_asset_expect("common.items.utility.coins")),
        None
    );
}

#[test]
fn bag_tab_takes_the_worst_colour() {
    assert_eq!(worst_equipped(&Inventory::with_empty()), None);
    let inv = equipped(vec![
        (ArmorSlot::Chest, damaged(BRONZE_CHEST, 6)),
        (ArmorSlot::Head, damaged(BRONZE_HEAD, 11)),
    ]);
    assert_eq!(worst_equipped(&inv), Some(STEPS[3].1));
    assert_eq!(worn_equipped(&inv).len(), 2);

    let inv = equipped(vec![
        (ArmorSlot::Chest, damaged(BRONZE_CHEST, 2)),
        (ArmorSlot::Head, damaged(BRONZE_HEAD, 9)),
    ]);
    assert_eq!(worst_equipped(&inv), Some(STEPS[1].1));
    let worn = worn_equipped(&inv);
    assert_eq!(worn.len(), 1);
    assert_eq!(worn[0].1, STEPS[1].1);
}
