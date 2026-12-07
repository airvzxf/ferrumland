use super::*;

const STEEL_CHEST: &str = "common.items.armor.mail.steel.chest";
const STEEL_SHOULDER: &str = "common.items.armor.mail.steel.shoulder";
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

fn inventory_with(coins: u32, items: Vec<Item>) -> Inventory {
    let mut inv = Inventory::with_empty();
    if coins > 0 {
        let mut c = Item::new_from_asset_expect(COIN_ITEM);
        c.set_amount(coins).unwrap();
        inv.push(c).unwrap();
    }
    for item in items {
        inv.push(item).unwrap();
    }
    inv
}

#[test]
fn broken_main_part_costs_twice_the_tier_price() {
    for (t, price) in FULL_REPAIR_COST.iter().enumerate() {
        let max = durability_tier::max_for_tier(t);
        assert_eq!(cost(t, Part::Main, max), price * BROKEN_SURCHARGE);
        assert!(cost(t, Part::Main, max - 1) <= *price);
    }
}

#[test]
fn surcharge_only_applies_when_broken() {
    assert_eq!(cost(0, Part::Main, 11), 19); // 20 * 11 / 12 = 18.3 -> 19
    assert_eq!(cost(2, Part::Main, 17), 142); // 150 * 17 / 18 = 141.7 -> 142
    assert_eq!(cost(2, Part::Main, 18), 300);
    assert_eq!(cost(2, Part::Main, 18 + 5), 300);
}

#[test]
fn minor_parts_cost_half() {
    assert_eq!(cost(2, Part::Minor, 18), 150);
    assert_eq!(cost(5, Part::Minor, 27), 1200);
    assert_eq!(cost(2, Part::Minor, 6), 25); // 150 * 6 / 36
}

#[test]
fn price_follows_lost_durability_rounded_up() {
    assert_eq!(cost(2, Part::Main, 6), 50); // 150 * 6 / 18
    assert_eq!(cost(0, Part::Main, 6), 10); // 20 * 6 / 12
    assert_eq!(cost(0, Part::Minor, 1), 1); // 20 / 24 = 0.83 -> 1
    assert_eq!(cost(3, Part::Main, 0), 0);
}

#[test]
fn metal_decides_the_tier_otherwise_quality() {
    assert_eq!(tier(Some(Material::Steel), Quality::Low), 2);
    assert_eq!(tier(Some(Material::Orichalcum), Quality::Common), 5);
    assert_eq!(tier(Some(Material::Linen), Quality::High), 3);
    assert_eq!(tier(None, Quality::Low), 0);
    assert_eq!(tier(None, Quality::Artifact), 5);
}

#[test]
fn real_items_have_the_expected_price() {
    assert_eq!(item_cost(&damaged(STEEL_CHEST, 18)), 300);
    assert_eq!(item_cost(&damaged(STEEL_CHEST, 17)), 142);
    assert_eq!(item_cost(&damaged(STEEL_CHEST, 12)), 100); // 150 * 12 / 18
    assert_eq!(item_cost(&damaged(STEEL_SHOULDER, 18)), 150);
    assert_eq!(item_cost(&damaged(LINEN_CHEST, 12)), 40);
    assert_eq!(item_cost(&damaged(STEEL_CHEST, 0)), 0);
    assert_eq!(item_cost(&Item::new_from_asset_expect(COIN_ITEM)), 0);
}

#[test]
fn totals_add_every_damaged_item() {
    let inv = inventory_with(0, vec![
        damaged(STEEL_CHEST, 18),
        damaged(STEEL_SHOULDER, 18),
        damaged(LINEN_CHEST, 0),
    ]);
    assert_eq!(all_cost(&inv), 450);
    assert_eq!(equipped_cost(&inv), 0);
}

#[test]
fn repair_charges_the_price() {
    let ability_map = &AbilityMap::load().read();
    let msm = &MaterialStatManifest::load().read();
    let chest = damaged(STEEL_CHEST, 18);
    let mut inv = inventory_with(350, vec![chest.clone()]);
    let slot = Slot::Inventory(inv.get_slot_of_item(&chest).unwrap());

    assert!(pay_and_repair(&mut inv, slot, ability_map, msm));
    assert_eq!(coins(&inv), 50);
    assert_eq!(slot_cost(&inv, slot), 0);
    assert_eq!(item_at(&inv, slot).unwrap().durability_lost(), Some(0));
}

#[test]
fn no_repair_without_enough_coins() {
    let ability_map = &AbilityMap::load().read();
    let msm = &MaterialStatManifest::load().read();
    let chest = damaged(STEEL_CHEST, 18);
    let mut inv = inventory_with(299, vec![chest.clone()]);
    let slot = Slot::Inventory(inv.get_slot_of_item(&chest).unwrap());

    assert!(!pay_and_repair(&mut inv, slot, ability_map, msm));
    assert_eq!(coins(&inv), 299);
    assert_eq!(slot_cost(&inv, slot), 300);
}

#[test]
fn undamaged_items_are_not_charged() {
    let ability_map = &AbilityMap::load().read();
    let msm = &MaterialStatManifest::load().read();
    let chest = damaged(STEEL_CHEST, 0);
    let mut inv = inventory_with(200, vec![chest.clone()]);
    let slot = Slot::Inventory(inv.get_slot_of_item(&chest).unwrap());

    assert!(!pay_and_repair(&mut inv, slot, ability_map, msm));
    assert_eq!(coins(&inv), 200);
}
