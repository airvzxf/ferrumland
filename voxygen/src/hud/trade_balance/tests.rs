use super::*;
use common::{
    comp::inventory::slot::InvSlotId,
    trade::{Good, ReducedInventoryItem},
};

fn v(mine: f32, theirs: f32) -> Values { Values { mine, theirs } }

#[test]
fn buying_shows_what_is_missing_on_my_side() {
    // 4 items of the merchant worth 872, 10 of mine worth 10 each
    assert_eq!(line(v(0.0, 872.0)), Line::Short(872));
    assert_eq!(line(v(100.0, 872.0)), Line::Short(772));
}

#[test]
fn selling_shows_what_is_in_my_favour() {
    assert_eq!(line(v(300.0, 0.0)), Line::Favor(300));
    assert_eq!(line(v(800.0, 0.0)), Line::Favor(800));
}

#[test]
fn equal_offers_are_even() {
    assert_eq!(line(v(500.0, 500.0)), Line::Even);
    assert_eq!(line(v(500.4, 500.0)), Line::Even);
}

#[test]
fn a_fraction_missing_still_counts_as_missing() {
    assert_eq!(line(v(99.7, 100.0)), Line::Short(1));
}

#[test]
fn missing_matches_the_rule_the_merchant_accepts_with() {
    for (mine, theirs) in [
        (0.0, 0.0),
        (10.0, 9.99),
        (9.99, 10.0),
        (100.0, 100.0),
        (1537.5, 1538.0),
        (2000.0, 1.0),
    ] {
        let accepts = mine >= theirs;
        let short = matches!(line(v(mine, theirs)), Line::Short(_));
        assert_eq!(short, !accepts, "{mine} vs {theirs}");
    }
}

#[test]
fn a_favour_bigger_than_the_merchants_coins_is_capped() {
    assert_eq!(coin_cap(Line::Favor(2000), 1538), Some(1538));
    assert_eq!(coin_cap(Line::Favor(800), 1538), None);
    assert_eq!(coin_cap(Line::Favor(1538), 1538), None);
    assert_eq!(coin_cap(Line::Short(50), 0), None);
    assert_eq!(coin_cap(Line::Even, 0), None);
}

fn coins(amount: u32) -> ReducedInventoryItem {
    ReducedInventoryItem {
        name: ItemDefinitionIdOwned::Simple(COIN_ITEM.into()),
        amount,
    }
}

fn slot(i: u16) -> InvSlotId { InvSlotId::new(0, i) }

fn prices_with_coin_at(value: f32) -> SitePrices {
    SitePrices {
        values: [(Good::Coin, value)].into_iter().collect(),
        trader: None,
        markup: 1.0,
    }
}

fn prices() -> SitePrices { prices_with_coin_at(1.0) }

#[test]
fn the_coins_left_are_those_not_in_the_offer() {
    let inventory = ReducedInventory {
        inventory: [(slot(0), coins(1000)), (slot(1), coins(538))]
            .into_iter()
            .collect(),
    };
    assert_eq!(coins_left(&inventory, &HashMap::new()), 1538);
    let offer = [(slot(1), 38)].into_iter().collect();
    assert_eq!(coins_left(&inventory, &offer), 1500);
}

#[test]
fn coins_count_at_their_coin_value() {
    assert_eq!(coin_value(&prices()), 1.0);
    // Me (party 0) offers 300 coins; the merchant (party 1) offers nothing
    let offers = [[(slot(0), 300)].into_iter().collect(), HashMap::new()];
    let inventories = [
        Some(ReducedInventory {
            inventory: [(slot(0), coins(500))].into_iter().collect(),
        }),
        Some(ReducedInventory::default()),
    ];
    let both = values(Some(&prices()), &offers, &inventories, 0).unwrap();
    assert_eq!(both, v(300.0, 0.0));
    assert_eq!(line(both), Line::Favor(300));
    // The same from the other seat
    let offers = [offers[1].clone(), offers[0].clone()];
    let inventories = [inventories[1].clone(), inventories[0].clone()];
    let both = values(Some(&prices()), &offers, &inventories, 1).unwrap();
    assert_eq!(both, v(300.0, 0.0));
}

#[test]
fn without_prices_there_is_no_balance() {
    let offers = [HashMap::new(), HashMap::new()];
    assert_eq!(values(None, &offers, &[None, None], 0), None);
}

#[test]
fn selling_past_the_merchants_coins_says_how_many_it_has() {
    // Me (party 1) offers 2000 coins' worth; the merchant (party 0) has
    // 1538 coins and offers 38 of them
    let offers = [
        [(slot(0), 38)].into_iter().collect(),
        [(slot(0), 2038)].into_iter().collect(),
    ];
    let inventories = [
        Some(ReducedInventory {
            inventory: [(slot(0), coins(1538))].into_iter().collect(),
        }),
        Some(ReducedInventory {
            inventory: [(slot(0), coins(3000))].into_iter().collect(),
        }),
    ];
    let shown = summary(Some(&prices()), &offers, &inventories, 1).unwrap();
    assert_eq!(shown.values, v(2038.0, 38.0));
    assert_eq!(shown.line, Line::Favor(2000));
    assert_eq!(shown.coins, Some(1500));
    assert_eq!(summary(None, &offers, &inventories, 1), None);
}

#[test]
fn the_balance_is_in_coins_like_the_tooltips() {
    // Each coin is worth 2 here: 300 coins are worth 600
    let prices = prices_with_coin_at(2.0);
    assert_eq!(coin_value(&prices), 2.0);
    let offers = [[(slot(0), 300)].into_iter().collect(), HashMap::new()];
    let inventories = [
        Some(ReducedInventory {
            inventory: [(slot(0), coins(500))].into_iter().collect(),
        }),
        Some(ReducedInventory {
            inventory: [(slot(0), coins(200))].into_iter().collect(),
        }),
    ];
    assert_eq!(
        values(Some(&prices), &offers, &inventories, 0),
        Some(v(600.0, 0.0))
    );
    let shown = summary(Some(&prices), &offers, &inventories, 0).unwrap();
    assert_eq!(shown.values, v(300.0, 0.0));
    assert_eq!(shown.line, Line::Favor(300));
    // 300 coins in my favour, 200 left to the merchant
    assert_eq!(shown.coins, Some(200));
}

#[test]
fn what_i_get_rounds_down_to_a_tenth() {
    // Bamboo sells for 25.889 × 0.81 = 20.97: 21 coins would be rejected
    assert_eq!(coins_down(25.889 * 0.81), "20.9");
    assert_eq!(coins_down(20.0), "20.0");
    assert_eq!(coins_down(0.3), "0.3");
}

#[test]
fn what_i_pay_rounds_up_to_a_tenth() {
    assert_eq!(coins_up(25.889 * 4.0), "103.6");
    assert_eq!(coins_up(20.01), "20.1");
    assert_eq!(coins_up(0.3), "0.3");
    assert_eq!(coins_up(3.0), "3.0");
    assert_eq!(coins_up(0.0), "0.0");
}

#[test]
fn a_thief_pays_double_and_gets_half() {
    // Me (party 1) offers 100 coins against the merchant's 100 (party 0)
    let thief = prices().with_markup(2.0);
    let inventories = [
        Some(ReducedInventory {
            inventory: [(slot(0), coins(500))].into_iter().collect(),
        }),
        Some(ReducedInventory {
            inventory: [(slot(0), coins(500))].into_iter().collect(),
        }),
    ];
    let even = [
        [(slot(0), 100)].into_iter().collect(),
        [(slot(0), 100)].into_iter().collect(),
    ];
    let shown = summary(Some(&thief), &even, &inventories, 1).unwrap();
    // My 100 coins are worth 50 to the merchant: 100 more of mine balance it
    assert_eq!(shown.values, v(50.0, 100.0));
    assert_eq!(shown.line, Line::Short(100));
    let selling = [HashMap::new(), [(slot(0), 100)].into_iter().collect()];
    let shown = summary(Some(&thief), &selling, &inventories, 1).unwrap();
    assert_eq!(shown.line, Line::Favor(50));
    // Anybody else trades at par
    let fair = summary(Some(&prices()), &even, &inventories, 1).unwrap();
    assert_eq!(fair.line, Line::Even);
}
