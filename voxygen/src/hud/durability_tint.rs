//! Shows the durability items have left (ferrumland #89).
//!
//! Every item with durability has a bar along the bottom of its slot: full
//! when new, shorter with each point lost. Its colour goes from green to
//! yellow while more than half is left. From half the durability down the
//! slot also gets a coloured backdrop behind the icon, yellow at half and
//! redder at a quarter, a sixth and a twelfth of it (6, 3, 2 and 1 points of
//! 12), and the bar takes the same colour. The steps scale with the item's
//! own maximum (#149), so the red steps match the point where its stats start
//! to decay. The icon itself keeps its colours.

use crate::ui::slot::Wear;
use common::comp::{
    Inventory,
    inventory::durability_tier::max_durability,
    item::{Item, ItemDesc},
};
use conrod_core::Color;

/// Colour steps, from the first (half the durability left) to the worst: the
/// twelfths of the maximum left at or below which each one starts, and its
/// colour.
pub const STEPS: [(u32, Color); 4] = [
    (6, Color::Rgba(1.0, 0.9, 0.25, 1.0)),
    (3, Color::Rgba(1.0, 0.6, 0.2, 1.0)),
    (2, Color::Rgba(1.0, 0.4, 0.15, 1.0)),
    (1, Color::Rgba(1.0, 0.2, 0.15, 1.0)),
];

/// Colour of the bar of an item with all its durability left. It fades into
/// the first step's yellow as the item wears down to half.
pub const NEW: Color = Color::Rgba(0.3, 0.85, 0.3, 1.0);

/// Step of an item with `remaining` of `max` points left; `None` while more
/// than half is left.
pub fn step(remaining: u32, max: u32) -> Option<usize> {
    STEPS
        .iter()
        .rposition(|(twelfths, _)| remaining * 12 <= twelfths * max)
}

/// Durability shown on the slot of an item with `remaining` of `max` points
/// left.
pub fn wear(remaining: u32, max: u32) -> Wear {
    let left = if max == 0 {
        0.0
    } else {
        remaining.min(max) as f32 / max as f32
    };
    let backdrop = step(remaining, max).map(|s| STEPS[s].1);
    let bar = backdrop.unwrap_or_else(|| {
        // From yellow at half the durability to green with all of it
        let t = ((left - 0.5) * 2.0).clamp(0.0, 1.0);
        let (Color::Rgba(r0, g0, b0, _), Color::Rgba(r1, g1, b1, _)) = (STEPS[0].1, NEW) else {
            return NEW;
        };
        Color::Rgba(
            r0 + (r1 - r0) * t,
            g0 + (g1 - g0) * t,
            b0 + (b1 - b0) * t,
            1.0,
        )
    });
    Wear {
        left,
        bar,
        backdrop,
    }
}

/// Points left and maximum of `item`; `None` if it has no durability.
fn points(item: &dyn ItemDesc) -> Option<(u32, u32)> {
    if !item.has_durability() {
        return None;
    }
    let max = max_durability(item);
    Some((max.saturating_sub(item.durability_lost().unwrap_or(0)), max))
}

fn item_step(item: &dyn ItemDesc) -> Option<usize> {
    points(item).and_then(|(remaining, max)| step(remaining, max))
}

/// Durability shown on the slot of `item`; `None` if it has none.
pub fn item_wear(item: &dyn ItemDesc) -> Option<Wear> {
    points(item).map(|(remaining, max)| wear(remaining, max))
}

/// Colour of `item`'s step; `None` if it has no durability or more than half
/// left.
fn item_tint(item: &dyn ItemDesc) -> Option<Color> { item_step(item).map(|s| STEPS[s].1) }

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
