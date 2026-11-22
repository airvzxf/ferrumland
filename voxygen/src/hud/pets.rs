//! Rules about the player's own pets.

use common::{
    comp::{Alignment, Item, item::ItemTag},
    uid::Uid,
};
use std::collections::BTreeMap;

/// Whether the entity with `alignment` is a pet owned by the player `me`.
pub fn is_my_pet(alignment: Option<&Alignment>, me: Option<Uid>) -> bool {
    matches!((alignment, me), (Some(Alignment::Owned(owner)), Some(me)) if *owner == me)
}

/// Whether accepting a trade that gives away items for nothing must ask first.
/// Feeding your own pet is never a loss, so it doesn't ask (#37).
pub fn confirm_gift(partner_is_my_pet: bool) -> bool { !partner_is_my_pet }

/// Whether the pet takes `item` as food: the same rule its trade uses
/// (`ItemTag::Food`).
pub fn is_food(item: &Item) -> bool { item.tags().contains(&ItemTag::Food) }

/// The food a pet holds as `(name, amount)` stacks, merged per kind and sorted
/// by name: "3 x Apple Stick" (#38).
/// Uses a plain "x", like the rest of the HUD: the game font has no "×" (#38).
pub fn food_lines(food: impl IntoIterator<Item = (String, u32)>) -> Vec<String> {
    let mut kinds = BTreeMap::<String, u32>::new();
    for (name, amount) in food {
        *kinds.entry(name).or_default() += amount;
    }
    kinds
        .into_iter()
        .map(|(name, amount)| format!("{amount} x {name}"))
        .collect()
}

/// The pet's overhead name with its food next to it: "Wolf · 3 x Apple Stick"
/// (#38).
pub fn name_with_food(name: String, food: &[String]) -> String {
    if food.is_empty() {
        name
    } else {
        format!("{name} · {}", food.join(", "))
    }
}

#[cfg(test)] mod tests;
