//! How inventory windows (the bag and the trader's window) list their items:
//! the sort orders offered in their dropdowns and the search by name.

use common::{
    comp::{
        Inventory,
        inventory::{CustomOrder, InventorySortOrder, trade_pricing::TradePricing},
        item::{Item, TagExampleInfo},
    },
    trade::{Good, SitePrices},
};
use std::cmp::Ordering;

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

/// How the trader's window lists the trader's items (#45). It only changes
/// what is shown; the trader's inventory is never reordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TradeSort {
    /// The order the trader carries them in.
    Default,
    Name,
    Quality,
    /// The window opens with this order (#44).
    #[default]
    Category,
    Tag,
    Amount,
    Price,
}

/// The trader's sort orders, in dropdown order.
pub const TRADE_SORTS: [TradeSort; 7] = [
    TradeSort::Default,
    TradeSort::Name,
    TradeSort::Quality,
    TradeSort::Category,
    TradeSort::Tag,
    TradeSort::Amount,
    TradeSort::Price,
];

/// Translation key of the dropdown label for `sort`.
pub fn trade_sort_label(sort: TradeSort) -> &'static str {
    match sort {
        TradeSort::Default => "hud-bag-sort_default",
        TradeSort::Name => bag_order_label(InventorySortOrder::Name),
        TradeSort::Quality => bag_order_label(InventorySortOrder::Quality),
        TradeSort::Category => bag_order_label(InventorySortOrder::Category),
        TradeSort::Tag => bag_order_label(InventorySortOrder::Tag),
        TradeSort::Amount => bag_order_label(InventorySortOrder::Amount),
        TradeSort::Price => "hud-bag-sort_by_price",
    }
}

/// Whether `sort` lists the biggest first unless reversed: quality, amount
/// and price; names and tags go from A to Z.
pub fn descending_first(sort: TradeSort) -> bool {
    matches!(
        sort,
        TradeSort::Quality | TradeSort::Amount | TradeSort::Price
    )
}

/// Applies the direction to `ascending`, the order from smallest to biggest.
pub fn directed(sort: TradeSort, reversed: bool, ascending: Ordering) -> Ordering {
    if descending_first(sort) != reversed {
        ascending.reverse()
    } else {
        ascending
    }
}

/// Order of two of the trader's items for `sort`, from smallest to biggest.
/// Category uses the same rule as sorting the bag by category.
pub fn ascending(
    sort: TradeSort,
    a: &Item,
    b: &Item,
    name: impl Fn(&Item) -> String,
    price: impl Fn(&Item) -> f32,
) -> Ordering {
    let tag = |item: &Item| item.tags().first().map_or("", |tag| tag.name()).to_string();
    match sort {
        TradeSort::Default => Ordering::Equal,
        TradeSort::Name => name(a).cmp(&name(b)),
        TradeSort::Quality => a.quality().cmp(&b.quality()),
        TradeSort::Category => Inventory::order_by_custom(
            &[
                CustomOrder::KindPartial,
                CustomOrder::Quality,
                CustomOrder::KindFull,
                CustomOrder::Name,
            ],
            a,
            b,
        ),
        TradeSort::Tag => tag(a).cmp(&tag(b)),
        TradeSort::Amount => a.amount().cmp(&b.amount()),
        TradeSort::Price => price(a).total_cmp(&price(b)),
    }
}

/// Whether a slot is listed: the trader's window (`trader_sort` is set) never
/// shows empty slots (#44); the bag keeps them.
pub fn keeps_slot(trader_sort: Option<TradeSort>, has_item: bool) -> bool {
    trader_sort.is_none() || has_item
}

/// Coins the trader asks for one `item`: the buy price shown in its tooltip
/// (`util::price_desc`).
pub fn unit_price(prices: &SitePrices, item: &Item) -> f32 {
    let coin = prices.values.get(&Good::Coin).copied().unwrap_or(1.0);
    TradePricing::get_materials(&item.item_definition_id()).map_or(0.0, |materials| {
        materials
            .iter()
            .map(|(amount, good)| prices.values.get(good).copied().unwrap_or_default() * amount)
            .sum::<f32>()
            / coin
    })
}

/// What the trader's window shows: search text, order and direction.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TradeView {
    pub search: String,
    pub sort: TradeSort,
    pub reversed: bool,
}

/// A change asked for in the trader's window toolbar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TradeViewChange {
    Search(String),
    Sort(TradeSort),
    FlipDirection,
}

impl TradeView {
    pub fn apply(&mut self, change: TradeViewChange) {
        match change {
            TradeViewChange::Search(text) => self.search = text,
            TradeViewChange::Sort(sort) => {
                self.sort = sort;
                self.reversed = false;
            },
            TradeViewChange::FlipDirection => self.reversed = !self.reversed,
        }
    }

    /// A new trade starts with an empty search; the order stays.
    pub fn on_open(&mut self) { self.search.clear(); }
}

/// What clicking the bag's Equipment tab (or paging to it) does (#46).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GearTabClick {
    /// Open or close the equipment panel to the left of the bag.
    ToggleSidePanel,
    /// Show the equipment in the bag instead of the items.
    ShowInBag,
}

/// Outside a trade the Equipment tab toggles the side panel. While trading that
/// panel is hidden, so the tab shows the equipment in the bag as before.
pub fn gear_tab_click(trading: bool) -> GearTabClick {
    if trading {
        GearTabClick::ShowInBag
    } else {
        GearTabClick::ToggleSidePanel
    }
}

/// Whether the bag shows the equipment instead of its items: only while
/// trading.
pub fn bag_shows_gear(gear_tab_active: bool, trading: bool) -> bool { gear_tab_active && trading }

/// Whether the Equipment tab is drawn pressed: while its side panel is open, or
/// while trading when the bag shows the equipment.
pub fn gear_tab_lit(gear_tab_active: bool, side_panel_open: bool, trading: bool) -> bool {
    if trading {
        gear_tab_active
    } else {
        side_panel_open
    }
}

#[cfg(test)] mod tests;
