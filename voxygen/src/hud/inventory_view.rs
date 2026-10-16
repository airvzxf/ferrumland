//! How inventory windows (the bag and the trader's window) list their items:
//! the sort orders offered in their dropdowns and the search by name.

use common::comp::inventory::InventorySortOrder;

/// The bag's sort orders, in dropdown order (#41).
pub const BAG_ORDERS: [InventorySortOrder; 5] = [
    InventorySortOrder::Name,
    InventorySortOrder::Quality,
    InventorySortOrder::Category,
    InventorySortOrder::Tag,
    InventorySortOrder::Amount,
];

/// Position of `order` in [`BAG_ORDERS`].
pub fn bag_order_index(order: InventorySortOrder) -> usize {
    BAG_ORDERS.iter().position(|o| *o == order).unwrap_or(0)
}

/// Translation key of the dropdown label for `order`.
pub fn bag_order_label(order: InventorySortOrder) -> &'static str {
    match order {
        InventorySortOrder::Name => "hud-bag-sort_by_name",
        InventorySortOrder::Quality => "hud-bag-sort_by_quality",
        InventorySortOrder::Category => "hud-bag-sort_by_category",
        InventorySortOrder::Tag => "hud-bag-sort_by_tag",
        InventorySortOrder::Amount => "hud-bag-sort_by_quantity",
    }
}

/// Whether an item called `name` is shown for the search text `query`: every
/// word of the query appears in the name, ignoring case (#42).
pub fn matches(name: &str, query: &str) -> bool {
    let name = name.to_lowercase();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|word| name.contains(word))
}

#[cfg(test)] mod tests;
