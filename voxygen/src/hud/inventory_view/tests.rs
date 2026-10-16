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
