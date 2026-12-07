//! Colours worn items by the durability they have left (nemesis #89).
//!
//! An item turns yellow at half its durability and redder at a quarter, a
//! sixth and a twelfth of it (6, 3, 2 and 1 points of 12). The steps scale
//! with the item's own maximum (#149), so the red steps match the point where
//! its stats start to decay.

use common::comp::{
    Inventory,
    inventory::durability_tier::max_durability,
    item::{Item, ItemDesc},
};
use conrod_core::Color;

/// Colour steps, from the first (half the durability left) to the worst: the
/// twelfths of the maximum left at or below which each one starts, and its
/// colour, which multiplies the item icon.
pub const STEPS: [(u32, Color); 4] = [
    (6, Color::Rgba(1.0, 0.9, 0.25, 1.0)),
    (3, Color::Rgba(1.0, 0.6, 0.2, 1.0)),
    (2, Color::Rgba(1.0, 0.4, 0.15, 1.0)),
    (1, Color::Rgba(1.0, 0.2, 0.15, 1.0)),
];

/// Step of an item with `remaining` of `max` points left; `None` while more
/// than half is left.
pub fn step(remaining: u32, max: u32) -> Option<usize> {
    STEPS
        .iter()
        .rposition(|(twelfths, _)| remaining * 12 <= twelfths * max)
}

fn item_step(item: &dyn ItemDesc) -> Option<usize> {
    if !item.has_durability() {
        return None;
    }
    let max = max_durability(item);
    step(max.saturating_sub(item.durability_lost().unwrap_or(0)), max)
}

/// Colour of `item`; `None` if it has no durability or more than half left.
pub fn item_tint(item: &dyn ItemDesc) -> Option<Color> { item_step(item).map(|s| STEPS[s].1) }

/// Colour of the most worn equipped item.
pub fn worst_equipped(inv: &Inventory) -> Option<Color> {
    inv.equipped_items()
        .filter_map(|item| item_step(item))
        .max()
        .map(|s| STEPS[s].1)
}

/// Equipped items with half their durability or less, with their colour, in
/// loadout order.
pub fn worn_equipped(inv: &Inventory) -> Vec<(&Item, Color)> {
    inv.equipped_items()
        .filter_map(|item| item_tint(item).map(|color| (item, color)))
        .collect()
}

#[cfg(test)] mod tests;
