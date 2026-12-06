//! Every item a player can hold must have an inventory icon; without one the
//! HUD shows the purple "not found" cube.

use super::ItemImagesSpec;
use common::{
    assets::AssetExt,
    comp::item::{all_items_expect, item_key::ItemKey},
};

/// Items that are not meant to reach a player: NPC-only gear, test items
/// and placeholders.
const EXCEPTIONS: &[&str] = &[
    "common.items.recipes.default",
    "common.items.testing.",
    "common.items.weapons.empty.empty",
    "common.items.npc_armor.",
    "common.items.npc_weapons.",
    // Templates of modular weapon parts: a crafted part is keyed by its
    // material too (ItemKey::ModularWeaponComponent), which has its own icon.
    "common.items.modular.weapon.primary.",
];

#[test]
fn every_simple_item_has_an_icon() {
    let manifest = ItemImagesSpec::load_expect("voxygen.item_image_manifest");
    let manifest = &manifest.read().0;

    let mut missing: Vec<String> = all_items_expect()
        .iter()
        .filter_map(|item| match ItemKey::from(item) {
            ItemKey::Simple(id) => Some(id),
            _ => None,
        })
        .filter(|id| !EXCEPTIONS.iter().any(|prefix| id.starts_with(prefix)))
        .filter(|id| !manifest.contains_key(&ItemKey::Simple(id.clone())))
        .collect();
    missing.sort();
    missing.dedup();

    assert!(
        missing.is_empty(),
        "{} items have no icon in voxygen/item_image_manifest.ron: {missing:#?}",
        missing.len()
    );
}
