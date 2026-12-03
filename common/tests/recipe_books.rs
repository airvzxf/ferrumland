//! Recipe books only come from dungeon chests (#24), and NPC traders never
//! sell them (#25).

use std::{collections::HashSet, fs, path::Path};

use veloren_common::{
    assets::AssetExt,
    comp::{
        inventory::trade_pricing::TradePricing,
        item::{ItemDefinitionId, ItemDefinitionIdOwned},
    },
    lottery::{LootSpec, Lottery},
    trade::Good,
};

const BOOKS: &str = "common.items.recipes.";
/// Given to every new character, so it needs no other source.
const DEFAULT_BOOK: &str = "common.items.recipes.default";

fn assets() -> &'static Path { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets")) }

/// The asset specifiers of every `.ron` file under `dir`, recursively.
fn specifiers(dir: &str) -> Vec<String> {
    fn walk(root: &Path, path: &Path, out: &mut Vec<String>) {
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else if path.extension().is_some_and(|ext| ext == "ron") {
                let relative = path.strip_prefix(root).unwrap().with_extension("");
                let parts: Vec<_> = relative.iter().map(|p| p.to_str().unwrap()).collect();
                out.push(parts.join("."));
            }
        }
    }
    let mut out = Vec::new();
    walk(assets(), &assets().join(dir.replace('.', "/")), &mut out);
    out.sort();
    out
}

/// Every item a loot spec can drop, following nested loot tables.
fn items(spec: &LootSpec<String>, out: &mut HashSet<String>) {
    match spec {
        LootSpec::Item(id) => {
            out.insert(id.clone());
        },
        LootSpec::LootTable(id) => table_items(id, out),
        LootSpec::MultiDrop(spec, _, _) => items(spec, out),
        LootSpec::All(specs) => specs.iter().for_each(|spec| items(spec, out)),
        LootSpec::Lottery(table) => table.iter().for_each(|(_, spec)| items(spec, out)),
        _ => {},
    }
}

fn table_items(id: &str, out: &mut HashSet<String>) {
    let table = Lottery::<LootSpec<String>>::load_expect(id).read();
    table.iter().for_each(|(_, spec)| items(spec, out));
}

fn books_in_table(id: &str) -> HashSet<String> {
    let mut found = HashSet::new();
    table_items(id, &mut found);
    found.retain(|item| item.starts_with(BOOKS));
    found
}

fn book(name: &str) -> String { format!("{BOOKS}{name}") }

#[test]
fn no_book_outside_dungeons() {
    for table in [
        "common.loot_tables.sprite.chest",
        "common.loot_tables.sprite.chest-buried",
        "common.loot_tables.sprite.crate",
        "common.loot_tables.spot.pirate_hideout",
        "common.loot_tables.spot.witch",
        "common.loot_tables.humanoids.grim_salvager",
    ] {
        assert_eq!(books_in_table(table), HashSet::new(), "{table}");
    }
}

#[test]
fn no_loot_table_outside_dungeons_drops_books() {
    for table in specifiers("common.loot_tables") {
        if table.starts_with("common.loot_tables.dungeon.") {
            continue;
        }
        assert_eq!(books_in_table(&table), HashSet::new(), "{table}");
    }
}

#[test]
fn every_book_drops_in_some_dungeon() {
    let mut dungeon = HashSet::new();
    for table in specifiers("common.loot_tables.dungeon") {
        table_items(&table, &mut dungeon);
    }
    for book in specifiers("common.items.recipes") {
        if book != DEFAULT_BOOK {
            assert!(dungeon.contains(&book), "{book} has no dungeon source");
        }
    }
}

#[test]
fn low_level_dungeons_drop_lanterns_and_basic_equipment() {
    for chest in [
        "common.loot_tables.dungeon.gnarling.chest",
        "common.loot_tables.dungeon.adlet.chest",
    ] {
        let books = books_in_table(chest);
        assert!(books.contains(&book("lanterns")), "{chest}: {books:?}");
        assert!(
            books.contains(&book("equipment.basic")),
            "{chest}: {books:?}"
        );
    }
}

#[test]
fn instruments_and_gliders_wait_for_sahagin_and_haniwa() {
    let adlet = books_in_table("common.loot_tables.dungeon.adlet.chest");
    assert!(!adlet.contains(&book("instruments")), "{adlet:?}");
    assert!(!adlet.contains(&book("gliders")), "{adlet:?}");
    for chest in [
        "common.loot_tables.dungeon.sahagin.chest",
        "common.loot_tables.dungeon.haniwa.chest",
    ] {
        let books = books_in_table(chest);
        assert!(books.contains(&book("instruments")), "{chest}: {books:?}");
        assert!(books.contains(&book("gliders")), "{chest}: {books:?}");
    }
}

#[test]
fn village_npcs_carry_no_books() {
    for entity in specifiers("common.entity.village") {
        let path = assets()
            .join(entity.replace('.', "/"))
            .with_extension("ron");
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains(BOOKS), "{}", path.display());
    }
}

#[test]
fn traders_never_stock_books() {
    // With plenty of every good, a trader can stock every item it is allowed
    // to sell.
    let mut stock: hashbrown::HashMap<Good, f32> = [
        Good::Food,
        Good::Wood,
        Good::Stone,
        Good::Tools,
        Good::Armor,
        Good::Ingredients,
        Good::Potions,
        Good::Coin,
        Good::Recipe,
    ]
    .into_iter()
    .map(|good| (good, 1e12))
    .collect();
    let wares = TradePricing::random_items(&mut stock, 100_000, true, false, 1, |_| true);
    assert!(wares.len() > 100, "{}", wares.len());
    let books: Vec<_> = wares
        .iter()
        .filter(
            |(item, _)| matches!(item, ItemDefinitionIdOwned::Simple(id) if id.starts_with(BOOKS)),
        )
        .collect();
    assert!(books.is_empty(), "{books:?}");
}

#[test]
fn books_keep_a_price_so_players_can_sell_them() {
    for book in specifiers("common.items.recipes") {
        if book != DEFAULT_BOOK {
            assert!(
                TradePricing::get_materials(&ItemDefinitionId::Simple(book.as_str().into()))
                    .is_some(),
                "{book}"
            );
        }
    }
}
