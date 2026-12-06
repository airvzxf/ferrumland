//! Approximate value of an item outside a trade (#62).
//!
//! Real prices depend on the site and are only known during a trade. Outside
//! one, the tooltip shows a reference value: what the item would sell for if
//! every good had the same price, marked as approximate.

use common::{
    comp::{inventory::trade_pricing::TradePricing, item::ItemDesc},
    trade::Good,
};
use i18n::{Localization, fluent_args};
use std::borrow::Cow;

/// Sell value, in coins, of an item made of `materials` (amount, good), when
/// every good is worth one coin, after the sell discount of `good`.
pub fn reference_coins(materials: &[(f32, Good)], sell_discount: f32) -> f32 {
    materials.iter().map(|(amount, _)| amount).sum::<f32>() * sell_discount
}

/// The tooltip line with the approximate value of `item`, or `None` when the
/// item has no price (it cannot be traded).
pub fn approx_value_desc<'a>(item: &dyn ItemDesc, i18n: &'a Localization) -> Option<Cow<'a, str>> {
    let id = item.item_definition_id();
    let materials = TradePricing::get_materials(&id)?;
    let good = TradePricing::good_from_itemdef_id(id);
    let coins = reference_coins(&materials, good.sell_discount(item.quality()));
    if coins <= 0.0 {
        return None;
    }
    Some(i18n.get_msg_ctx("hud-trade-approx_value", &fluent_args! {
        "coin_num" => coins,
        "coin_formatted" => super::trade_balance::coins_down(coins),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_material_amounts() {
        let materials = [(2.0, Good::Wood), (3.0, Good::Ingredients)];
        assert!((reference_coins(&materials, 1.0) - 5.0).abs() < 1e-5);
    }

    #[test]
    fn applies_the_sell_discount() {
        let materials = [(10.0, Good::Armor)];
        assert!((reference_coins(&materials, 0.9) - 9.0).abs() < 1e-5);
    }

    #[test]
    fn coins_are_worth_one_coin() {
        let id = common::comp::item::ItemDefinitionId::Simple("common.items.utility.coins".into());
        let materials = TradePricing::get_materials(&id).expect("coins have a price");
        assert!((reference_coins(&materials, 1.0) - 1.0).abs() < 1e-3);
    }
}
