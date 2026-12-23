//! Maximum durability grows with the item tier (ferrumland #149).
//!
//! Bronze/Low items keep the base of [`super::item::Item::MAX_DURABILITY`]
//! points and every tier above adds 3, up to 27 for Orichalcum/Legendary. Only
//! the durability lost is saved, so the maximum is derived from the tier and
//! old saves need no migration: an item that already lost some points keeps
//! that number and only gets more room left. Stats start to decay in the last
//! 25 % of the maximum, the point where the HUD colours the item red (#89).

use super::{
    item::{ItemDesc, ItemTag},
    repair_cost,
};

/// Maximum durability per tier, indexed like [`repair_cost::tier`]: Bronze/Low,
/// Iron/Common, Steel/Moderate, Cobalt/High, Bloodsteel/Epic,
/// Orichalcum/Legendary.
pub const MAX_BY_TIER: [u32; 6] = [12, 15, 18, 21, 24, 27];

/// Fraction of its stats a broken item keeps.
pub const MIN_STATS_FRACTION: f32 = 0.25;

/// Maximum durability of `tier`; tiers past the table use the last entry.
pub fn max_for_tier(tier: usize) -> u32 { MAX_BY_TIER[tier.min(MAX_BY_TIER.len() - 1)] }

/// Tier of `item`: its metal material if it has one, otherwise its quality.
pub fn item_tier<T: ItemDesc + ?Sized>(item: &T) -> usize {
    let material = item.tags().into_iter().find_map(|tag| match tag {
        ItemTag::Material(material) => Some(material),
        _ => None,
    });
    repair_cost::tier(material, item.quality())
}

/// Maximum durability of `item`.
pub fn max_durability<T: ItemDesc + ?Sized>(item: &T) -> u32 { max_for_tier(item_tier(item)) }

/// Points an item can lose before its stats start to decay: all but the last
/// quarter of `max` (9 of 12, 21 of 27).
pub fn decay_threshold(max: u32) -> u32 { max - max / 4 }

/// Fraction of its stats an item keeps after losing `lost` of `max` points:
/// 1 up to [`decay_threshold`], then down in a straight line to
/// [`MIN_STATS_FRACTION`] when broken.
pub fn stats_fraction(lost: u32, max: u32) -> f32 {
    let threshold = decay_threshold(max);
    let decay = lost.min(max).saturating_sub(threshold) as f32 / (max - threshold).max(1) as f32;
    (1.0 - decay) * (1.0 - MIN_STATS_FRACTION) + MIN_STATS_FRACTION
}

#[cfg(test)] mod tests;
