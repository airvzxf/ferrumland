use super::*;

#[test]
fn every_bag_order_points_back_to_itself() {
    for order in BAG_ORDERS {
        assert_eq!(BAG_ORDERS[bag_order_index(order)], order);
    }
}

#[test]
fn bag_orders_use_the_existing_sort_labels() {
    assert_eq!(
        bag_order_label(InventorySortOrder::Name),
        "hud-bag-sort_by_name"
    );
    assert_eq!(
        bag_order_label(InventorySortOrder::Quality),
        "hud-bag-sort_by_quality"
    );
    assert_eq!(
        bag_order_label(InventorySortOrder::Category),
        "hud-bag-sort_by_category"
    );
    assert_eq!(
        bag_order_label(InventorySortOrder::Tag),
        "hud-bag-sort_by_tag"
    );
    assert_eq!(
        bag_order_label(InventorySortOrder::Amount),
        "hud-bag-sort_by_quantity"
    );
}

#[test]
fn an_empty_search_shows_everything() {
    assert!(matches("Iron Sword", ""));
    assert!(matches("Iron Sword", "   "));
}

#[test]
fn search_ignores_case() {
    assert!(matches("Iron Sword", "sWoRd"));
}

#[test]
fn every_word_of_the_search_must_appear() {
    assert!(matches("Minor Potion of Healing", "pot heal"));
    assert!(!matches("Minor Potion of Healing", "pot mana"));
}

#[test]
fn a_name_without_the_text_is_hidden() {
    assert!(!matches("Apple", "sword"));
}

#[test]
fn trade_sorts_reuse_the_bag_labels_and_add_default_and_price() {
    assert_eq!(trade_sort_label(TradeSort::Default), "hud-bag-sort_default");
    assert_eq!(trade_sort_label(TradeSort::Name), "hud-bag-sort_by_name");
    assert_eq!(
        trade_sort_label(TradeSort::Amount),
        "hud-bag-sort_by_quantity"
    );
    assert_eq!(trade_sort_label(TradeSort::Price), "hud-bag-sort_by_price");
}

#[test]
fn quality_amount_and_price_list_the_biggest_first() {
    for sort in [TradeSort::Quality, TradeSort::Amount, TradeSort::Price] {
        assert_eq!(directed(sort, false, Ordering::Less), Ordering::Greater);
    }
}

#[test]
fn names_and_tags_go_from_a_to_z() {
    for sort in [TradeSort::Name, TradeSort::Tag, TradeSort::Category] {
        assert_eq!(directed(sort, false, Ordering::Less), Ordering::Less);
    }
}

#[test]
fn the_direction_button_reverses_the_order() {
    assert_eq!(
        directed(TradeSort::Price, true, Ordering::Less),
        Ordering::Less
    );
    assert_eq!(
        directed(TradeSort::Name, true, Ordering::Less),
        Ordering::Greater
    );
}

#[test]
fn picking_an_order_starts_in_its_natural_direction() {
    let mut view = TradeView {
        reversed: true,
        ..TradeView::default()
    };
    view.apply(TradeViewChange::Sort(TradeSort::Price));
    assert_eq!(view.sort, TradeSort::Price);
    assert!(!view.reversed);
}

#[test]
fn flipping_twice_restores_the_direction() {
    let mut view = TradeView::default();
    view.apply(TradeViewChange::FlipDirection);
    assert!(view.reversed);
    view.apply(TradeViewChange::FlipDirection);
    assert!(!view.reversed);
}

#[test]
fn typing_sets_the_search() {
    let mut view = TradeView::default();
    view.apply(TradeViewChange::Search("sword".into()));
    assert_eq!(view.search, "sword");
}

#[test]
fn a_new_trade_clears_the_search_but_keeps_the_order() {
    let mut view = TradeView {
        search: "sword".into(),
        sort: TradeSort::Price,
        reversed: true,
    };
    view.on_open();
    assert_eq!(view, TradeView {
        search: String::new(),
        sort: TradeSort::Price,
        reversed: true,
    });
}

// All of the trader's items together (#44)

#[test]
fn trader_window_opens_sorted_by_category() {
    assert_eq!(TradeView::default().sort, TradeSort::Category);
    assert!(!TradeView::default().reversed);
}

#[test]
fn trader_window_never_shows_empty_slots() {
    for sort in TRADE_SORTS {
        assert!(!keeps_slot(Some(sort), false), "{sort:?}");
        assert!(keeps_slot(Some(sort), true), "{sort:?}");
    }
}

#[test]
fn bag_keeps_its_empty_slots() {
    assert!(keeps_slot(None, false));
    assert!(keeps_slot(None, true));
}

#[test]
fn default_order_is_still_offered() {
    assert_eq!(TRADE_SORTS[0], TradeSort::Default);
}

#[test]
fn the_equipment_tab_opens_the_side_panel_outside_a_trade() {
    assert_eq!(gear_tab_click(false), GearTabClick::ToggleSidePanel);
}

#[test]
fn while_trading_the_equipment_tab_still_shows_in_the_bag() {
    // The side panel is hidden while trading, so the tab keeps its old behaviour.
    assert_eq!(gear_tab_click(true), GearTabClick::ShowInBag);
}

#[test]
fn outside_a_trade_the_bag_always_shows_items() {
    assert!(!bag_shows_gear(true, false));
    assert!(!bag_shows_gear(false, false));
    assert!(bag_shows_gear(true, true));
    assert!(!bag_shows_gear(false, true));
}

#[test]
fn the_equipment_tab_is_lit_while_its_side_panel_is_open() {
    assert!(gear_tab_lit(false, true, false));
    assert!(!gear_tab_lit(false, false, false));
    // While trading it is lit when the bag shows the equipment.
    assert!(gear_tab_lit(true, true, true));
    assert!(!gear_tab_lit(false, true, true));
}
