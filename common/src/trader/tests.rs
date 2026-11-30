use super::*;
use crate::{
    comp::{
        Inventory,
        inventory::{slot::InvSlotId, trade_pricing::TradePricing},
        item::Item,
    },
    trade::{ReducedInventory, SitePrices},
};
use hashbrown::HashMap;

fn item(id: &str) -> Item { Item::new_from_asset_expect(id) }

fn buys(kind: TraderKind, id: &str) -> bool { kind.buys(&item(id)) }

const IRON_INGOT: &str = "common.items.mineral.ingot.iron";
const RUGGED_CHEST: &str = "common.items.armor.rugged.chest";
const SWORD: &str = "common.items.weapons.sword.starter";
const BOW: &str = "common.items.weapons.bow.starter";
const APPLE: &str = "common.items.food.apple";
const MINOR_POTION: &str = "common.items.consumable.potion_minor";
const EMPTY_VIAL: &str = "common.items.crafting_ing.empty_vial";
const LEATHER: &str = "common.items.crafting_ing.leather.simple_leather";
const HIDE: &str = "common.items.crafting_ing.hide.animal_hide";
const SUNFLOWER: &str = "common.items.flowers.sunflower";
const LINEN: &str = "common.items.crafting_ing.cloth.linen";

#[test]
fn professions_map_to_traders() {
    use TraderKind::*;
    let cases = [
        (Profession::Merchant, Some(Merchant)),
        (Profession::Blacksmith, Some(Blacksmith)),
        (Profession::Alchemist, Some(Alchemist)),
        (Profession::Chef, Some(Cook)),
        (Profession::Farmer, Some(Cook)),
        (Profession::Hunter, Some(Hunter)),
        (Profession::Herbalist, Some(Herbalist)),
        (Profession::Guard, None),
    ];
    for (profession, trader) in cases {
        assert_eq!(
            TraderKind::from_profession(&profession),
            trader,
            "{profession:?}"
        );
    }
}

#[test]
fn blacksmith_buys_weapons_armour_and_metal_only() {
    for id in [IRON_INGOT, RUGGED_CHEST, SWORD] {
        assert!(buys(TraderKind::Blacksmith, id), "{id}");
    }
    for id in [BOW, APPLE, MINOR_POTION, LEATHER] {
        assert!(!buys(TraderKind::Blacksmith, id), "{id}");
    }
}

#[test]
fn hunter_buys_hides_leather_and_bows_only() {
    for id in [BOW, LEATHER, HIDE] {
        assert!(buys(TraderKind::Hunter, id), "{id}");
    }
    for id in [SWORD, IRON_INGOT, APPLE] {
        assert!(!buys(TraderKind::Hunter, id), "{id}");
    }
}

#[test]
fn alchemist_cook_and_herbalist_buy_their_goods_only() {
    assert!(buys(TraderKind::Alchemist, MINOR_POTION));
    assert!(buys(TraderKind::Alchemist, EMPTY_VIAL));
    assert!(!buys(TraderKind::Alchemist, APPLE));
    assert!(buys(TraderKind::Cook, APPLE));
    assert!(!buys(TraderKind::Cook, MINOR_POTION));
    assert!(buys(TraderKind::Herbalist, SUNFLOWER));
    assert!(!buys(TraderKind::Herbalist, IRON_INGOT));
}

#[test]
fn merchant_buys_what_no_specialist_does() {
    assert!(buys(TraderKind::Merchant, LINEN));
    for id in [IRON_INGOT, BOW, APPLE, MINOR_POTION, SUNFLOWER] {
        assert!(!buys(TraderKind::Merchant, id), "{id}");
    }
}

#[test]
fn everyone_takes_coins() {
    for kind in SPECIALISTS.into_iter().chain([TraderKind::Merchant]) {
        assert!(buys(kind, COINS), "{kind:?}");
    }
}

#[test]
fn buy_markup_grows_with_quality_and_spares_coins() {
    let table = [
        (Quality::Low, 3.0),
        (Quality::Common, 4.0),
        (Quality::Moderate, 6.0),
        (Quality::High, 8.0),
        (Quality::Epic, 10.0),
        (Quality::Legendary, 12.0),
        (Quality::Artifact, 12.0),
    ];
    for (quality, markup) in table {
        assert_eq!(
            buy_markup(Good::Ingredients, quality),
            markup,
            "{quality:?}"
        );
    }
    assert_eq!(buy_markup(Good::Coin, Quality::Common), 1.0);
}

/// Prices where every good is worth 1, so an item is worth its material count.
fn flat_prices(trader: Option<TraderKind>) -> SitePrices {
    let mut values = HashMap::new();
    for id in [IRON_INGOT, APPLE] {
        let materials =
            TradePricing::get_materials(&item(id).item_definition_id()).expect("priced");
        for (_, good) in materials.iter() {
            values.insert(*good, 1.0);
        }
    }
    SitePrices {
        values,
        trader,
        markup: 1.0,
    }
}

/// One `id` offered by side 0.
fn offer(id: &str) -> ([HashMap<InvSlotId, u32>; 2], [Option<ReducedInventory>; 2]) {
    let mut inventory = Inventory::with_empty();
    inventory
        .push(item(id))
        .expect("room in an empty inventory");
    let reduced = ReducedInventory::from(&inventory);
    let slot = *reduced.inventory.keys().next().expect("the pushed item");
    ([HashMap::from([(slot, 1)]), HashMap::new()], [
        Some(reduced),
        None,
    ])
}

#[test]
fn balance_refuses_what_the_trader_does_not_buy() {
    let prices = flat_prices(Some(TraderKind::Blacksmith));
    let (offers, inventories) = offer(APPLE);
    assert_eq!(prices.balance(&offers, &inventories, 0, true), None);
    let (offers, inventories) = offer(IRON_INGOT);
    assert!(prices.balance(&offers, &inventories, 0, true).is_some());
}

#[test]
fn balance_charges_the_markup_when_the_trader_sells() {
    let prices = flat_prices(Some(TraderKind::Blacksmith));
    let (offers, inventories) = offer(IRON_INGOT);
    let ingot = item(IRON_INGOT);
    let value = prices
        .unit_value(&ingot.item_definition_id())
        .expect("priced");
    let markup = buy_markup(Good::Ingredients, ingot.quality());
    let charged = prices
        .balance(&offers, &inventories, 0, false)
        .expect("priced");
    assert!(
        (charged - value * markup).abs() < 1e-3,
        "{charged} != {value} × {markup}"
    );
    // Sold back, the markup is gone.
    let paid = prices
        .balance(&offers, &inventories, 0, true)
        .expect("priced");
    assert!(paid <= value, "{paid} > {value}");
}

#[test]
fn prices_without_a_trader_buy_everything() {
    let prices = flat_prices(None);
    let (offers, inventories) = offer(APPLE);
    assert!(prices.balance(&offers, &inventories, 0, true).is_some());
}
