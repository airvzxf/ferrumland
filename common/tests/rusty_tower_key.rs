//! The Rusty Tower Key opens the mage towers and a side door of the dwarven
//! mine, and the Forgemaster, the mine's boss, is where players get it (#48).

use veloren_common::{
    assets::AssetExt,
    comp::Item,
    lottery::{LootSpec, Lottery},
};

const KEY: &str = "common.items.keys.rusty_tower_key";
const FORGEMASTER: &str = "common.loot_tables.dungeon.dwarven_quarry.forgemaster";

/// Every item a loot spec can drop, through nested `All`, `MultiDrop` and
/// `Lottery`.
fn items(spec: &LootSpec<String>, out: &mut Vec<String>) {
    match spec {
        LootSpec::Item(id) => out.push(id.clone()),
        LootSpec::MultiDrop(spec, _, _) => items(spec, out),
        LootSpec::All(specs) => specs.iter().for_each(|spec| items(spec, out)),
        LootSpec::Lottery(table) => table.iter().for_each(|(_, spec)| items(spec, out)),
        _ => {},
    }
}

#[test]
fn the_key_item_exists() { Item::new_from_asset_expect(KEY); }

#[test]
fn the_forgemaster_always_drops_the_key() {
    let table = Lottery::<LootSpec<String>>::load_expect(FORGEMASTER).read();
    // Its only entry drops everything at once, so the key is guaranteed.
    assert_eq!(table.iter().count(), 1);
    let mut dropped = Vec::new();
    table.iter().for_each(|(_, spec)| items(spec, &mut dropped));
    assert!(dropped.iter().any(|id| id == KEY), "{dropped:?}");
}
