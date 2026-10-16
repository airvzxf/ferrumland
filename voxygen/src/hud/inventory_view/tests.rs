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
