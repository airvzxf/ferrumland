use super::*;
use crate::comp::inventory::item::{
    Item, Material, MaterialStatManifest, ToolKind, modular::generate_weapons, tool::AbilityMap,
};

const BRONZE_CHEST: &str = "common.items.armor.mail.bronze.chest";
const STEEL_CHEST: &str = "common.items.armor.mail.steel.chest";
const ORICHALCUM_CHEST: &str = "common.items.armor.mail.orichalcum.chest";
const LINEN_CHEST: &str = "common.items.armor.cloth.linen.chest";

fn damaged(asset: &str, points: u32) -> Item {
    let ability_map = &AbilityMap::load().read();
    let msm = &MaterialStatManifest::load().read();
    let mut item = Item::new_from_asset_expect(asset);
    for _ in 0..points {
        item.increment_damage(ability_map, msm);
    }
    item
}

/// The formula used before #149, with a fixed maximum of 12.
fn old_fraction(lost: u32) -> f32 { (1.0 - lost.saturating_sub(9) as f32 / 3.0) * 0.75 + 0.25 }

#[test]
fn every_tier_adds_three_points() {
    assert_eq!(max_for_tier(0), Item::MAX_DURABILITY);
    for t in 1..MAX_BY_TIER.len() {
        assert_eq!(max_for_tier(t), max_for_tier(t - 1) + 3);
    }
    assert_eq!(max_for_tier(5), 27);
    assert_eq!(max_for_tier(99), 27);
}

#[test]
fn tier_comes_from_metal_or_quality() {
    assert_eq!(
        max_durability(&Item::new_from_asset_expect(BRONZE_CHEST)),
        12
    );
    assert_eq!(
        max_durability(&Item::new_from_asset_expect(STEEL_CHEST)),
        18
    );
    assert_eq!(
        max_durability(&Item::new_from_asset_expect(ORICHALCUM_CHEST)),
        27
    );
    let linen = Item::new_from_asset_expect(LINEN_CHEST);
    assert_eq!(
        max_durability(&linen),
        max_for_tier(repair_cost::tier(None, linen.quality()))
    );
}

#[test]
fn modular_weapons_use_their_metal() {
    let weapon = generate_weapons(ToolKind::Sword, Material::Cobalt, None)
        .unwrap()
        .remove(0);
    assert_eq!(max_durability(&weapon), 21);
}

#[test]
fn tier_zero_decays_like_before() {
    for lost in 0..=12 {
        assert!(
            (stats_fraction(lost, 12) - old_fraction(lost)).abs() < 1e-6,
            "lost {lost}"
        );
    }
}

#[test]
fn stats_drop_only_in_the_last_quarter() {
    for max in MAX_BY_TIER {
        let threshold = decay_threshold(max);
        assert!((max - threshold) * 4 <= max, "max {max}");
        assert!((max - threshold + 1) * 4 > max, "max {max}");
        assert_eq!(stats_fraction(threshold, max), 1.0);
        assert!(stats_fraction(threshold + 1, max) < 1.0);
        assert_eq!(stats_fraction(max, max), MIN_STATS_FRACTION);
        assert_eq!(stats_fraction(max + 4, max), MIN_STATS_FRACTION);
    }
    assert_eq!(decay_threshold(27), 21);
}

#[test]
fn high_tier_items_last_longer() {
    let steel = damaged(STEEL_CHEST, 20);
    assert_eq!(steel.durability_lost(), Some(18));
    assert_eq!(steel.stats_durability_multiplier().0, MIN_STATS_FRACTION);

    let steel = damaged(STEEL_CHEST, 12);
    assert_eq!(steel.durability_lost(), Some(12));
    assert_eq!(steel.stats_durability_multiplier().0, 1.0);

    let bronze = damaged(BRONZE_CHEST, 20);
    assert_eq!(bronze.durability_lost(), Some(12));
    assert_eq!(bronze.stats_durability_multiplier().0, MIN_STATS_FRACTION);
}
