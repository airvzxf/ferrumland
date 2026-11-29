//! Repairing weapons and armour costs coins (nemesis #29).
//!
//! The price depends on the item tier, on the kind of part and on how much
//! durability the item lost. The server charges it before repairing; the HUD
//! uses the same functions to show the price beforehand (#30).

use super::{
    Inventory,
    item::{
        Item, ItemDef, ItemKind, ItemTag, Material, MaterialStatManifest, Quality,
        armor::ArmorKind, tool::AbilityMap,
    },
    slot::Slot,
};
use crate::assets::AssetExt;
use std::sync::Arc;

/// Item used to pay for repairs.
pub const COIN_ITEM: &str = "common.items.utility.coins";

/// Coins for a full repair (all durability lost) of a main part, per tier:
/// Bronze/Low, Iron/Common, Steel/Moderate, Cobalt/High, Bloodsteel/Epic,
/// Orichalcum/Legendary.
pub const FULL_REPAIR_COST: [u32; 6] = [20, 60, 150, 300, 600, 1200];

/// A broken item (all durability lost) costs this many times the normal
/// price.
pub const BROKEN_SURCHARGE: u32 = 2;

/// Kind of part, which scales the price.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Weapons, chest and pants: full price.
    Main,
    /// Every other armour piece: half price.
    Minor,
}

/// Tier (index into [`FULL_REPAIR_COST`]). A metal material decides it;
/// any other item uses its quality, because cloth and hide tags are shared by
/// items of very different qualities.
pub fn tier(material: Option<Material>, quality: Quality) -> usize {
    match material {
        Some(Material::Bronze) => 0,
        Some(Material::Iron) => 1,
        Some(Material::Steel) => 2,
        Some(Material::Cobalt) => 3,
        Some(Material::Bloodsteel) => 4,
        Some(Material::Orichalcum) => 5,
        _ => match quality {
            Quality::Low => 0,
            Quality::Common => 1,
            Quality::Moderate => 2,
            Quality::High => 3,
            Quality::Epic => 4,
            Quality::Legendary | Quality::Artifact | Quality::Debug => 5,
        },
    }
}

/// Price in coins of repairing `lost` points of durability, rounded up, times
/// [`BROKEN_SURCHARGE`] when the item is broken.
pub fn cost(tier: usize, part: Part, lost: u32) -> u32 {
    let base = FULL_REPAIR_COST[tier.min(FULL_REPAIR_COST.len() - 1)];
    let lost = lost.min(Item::MAX_DURABILITY);
    let den = match part {
        Part::Main => Item::MAX_DURABILITY,
        Part::Minor => Item::MAX_DURABILITY * 2,
    };
    let price = (base * lost).div_ceil(den);
    if lost == Item::MAX_DURABILITY {
        price * BROKEN_SURCHARGE
    } else {
        price
    }
}

fn part(kind: &ItemKind) -> Part {
    match kind {
        ItemKind::Armor(armor) if !matches!(armor.kind, ArmorKind::Chest | ArmorKind::Pants) => {
            Part::Minor
        },
        _ => Part::Main,
    }
}

/// Price of repairing `item` now; 0 when it has no durability or is not
/// damaged.
pub fn item_cost(item: &Item) -> u32 {
    let lost = item.durability_lost().unwrap_or(0);
    if !item.has_durability() || lost == 0 {
        return 0;
    }
    let material = item.tags().into_iter().find_map(|tag| match tag {
        ItemTag::Material(m) => Some(m),
        _ => None,
    });
    cost(tier(material, item.quality()), part(&item.kind()), lost)
}

fn item_at(inv: &Inventory, slot: Slot) -> Option<&Item> {
    match slot {
        Slot::Inventory(s) => inv.get(s),
        Slot::Equip(s) => inv.equipped(s),
        Slot::Overflow(_) => None,
    }
}

/// Price of repairing the item in `slot`; 0 if empty or not damaged.
pub fn slot_cost(inv: &Inventory, slot: Slot) -> u32 { item_at(inv, slot).map_or(0, item_cost) }

/// Total price of repairing every damaged equipped item.
pub fn equipped_cost(inv: &Inventory) -> u32 {
    inv.equipped_items_with_slot()
        .map(|(_, item)| item_cost(item))
        .sum()
}

/// Total price of repairing every damaged item, equipped or in the bag.
pub fn all_cost(inv: &Inventory) -> u32 {
    equipped_cost(inv)
        + inv
            .slots_with_id()
            .filter_map(|(_, item)| item.as_ref().map(item_cost))
            .sum::<u32>()
}

fn coin_def() -> Arc<ItemDef> { Arc::<ItemDef>::load_expect_cloned(COIN_ITEM) }

/// Coins the player carries.
pub fn coins(inv: &Inventory) -> u64 { inv.item_count(&coin_def()) }

/// Charges the price and repairs the item in `slot`. Does nothing and returns
/// `false` if the item is not damaged or the player cannot pay.
pub fn pay_and_repair(
    inv: &mut Inventory,
    slot: Slot,
    ability_map: &AbilityMap,
    msm: &MaterialStatManifest,
) -> bool {
    let Some(item) = item_at(inv, slot) else {
        return false;
    };
    if item.durability_lost().unwrap_or(0) == 0 {
        return false;
    }
    let price = item_cost(item);
    if price > 0
        && inv
            .remove_item_amount(&coin_def(), price, ability_map, msm)
            .is_none()
    {
        return false;
    }
    inv.repair_item_at_slot(slot, ability_map, msm);
    true
}

#[cfg(test)] mod tests;
