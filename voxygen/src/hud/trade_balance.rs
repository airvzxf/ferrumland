//! The running balance of a trade with a merchant (ferrumland #49): the value
//! of each offer and how much is missing or left over on the player's side,
//! in coins like the item tooltips.
//!
//! The merchant accepts when the player's offer, with the sell discount, is
//! worth at least its own (`server/src/sys/agent/behavior_tree/
//! interaction.rs`, `TradingBehavior::RequireBalanced`). The values here come
//! from the same [`SitePrices::balance`] calls, so "missing" is exactly what
//! keeps the merchant from accepting.

use super::TEXT_COLOR;
use crate::ui::fonts::Fonts;
use common::{
    comp::inventory::{item::ItemDefinitionIdOwned, slot::InvSlotId, trade_pricing::TradePricing},
    trade::{ReducedInventory, SitePrices},
};
use conrod_core::{
    Color, Colorable, Positionable, Widget, WidgetCommon,
    widget::{self, Text},
    widget_ids,
};
use hashbrown::HashMap;
use i18n::Localization;

/// The item that is money.
pub const COIN_ITEM: &str = "common.items.utility.coins";

/// What each offer is worth to the merchant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Values {
    /// The player's offer, with the sell discount the merchant applies.
    pub mine: f32,
    /// The merchant's offer.
    pub theirs: f32,
}

/// The line between the two offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// The player's side needs this much more value: the merchant rejects.
    Short(u32),
    /// The player's side is worth this much more: the player may take up to
    /// this much more.
    Favor(u32),
    /// Even, or less than one coin in the player's favour.
    Even,
}

/// Both values, or `None` without prices: trades between players.
/// `me` is the player's party in `offers` and `inventories`.
pub fn values(
    prices: Option<&SitePrices>,
    offers: &[HashMap<InvSlotId, u32>; 2],
    inventories: &[Option<ReducedInventory>; 2],
    me: usize,
) -> Option<Values> {
    let prices = prices?;
    Some(Values {
        mine: prices.balance(offers, inventories, me, true)?,
        theirs: prices.balance(offers, inventories, 1 - me, false)?,
    })
}

/// The balance line for `values`. Missing value rounds up, so the line
/// never says "even" to a trade the merchant rejects.
pub fn line(values: Values) -> Line {
    let diff = values.mine - values.theirs;
    if diff < 0.0 {
        Line::Short((-diff).ceil() as u32)
    } else if diff >= 1.0 {
        Line::Favor(diff.floor() as u32)
    } else {
        Line::Even
    }
}

/// `coins` with one decimal, rounded down: what the player gets, so the
/// screen never promises a tenth more than the merchant pays (20.97 shows
/// 20.9, and 20 coins balance it).
pub fn coins_down(coins: f32) -> String {
    // The small margin keeps float noise (20.000002) from losing a tenth
    format!("{:.1}", ((coins * 10.0) + 1e-3).floor() / 10.0)
}

/// `coins` with one decimal, rounded up: what the player pays.
pub fn coins_up(coins: f32) -> String {
    // An empty offer rounds up to -0.0: adding 0.0 drops the sign
    format!("{:.1}", ((coins * 10.0) - 1e-3).ceil() / 10.0 + 0.0)
}

/// The coins the merchant can still add: those in its inventory and not yet
/// in its offer.
pub fn coins_left(inventory: &ReducedInventory, offer: &HashMap<InvSlotId, u32>) -> u32 {
    inventory
        .inventory
        .iter()
        .filter(|(_, item)| item.name == ItemDefinitionIdOwned::Simple(COIN_ITEM.into()))
        .map(|(slot, item)| {
            item.amount
                .saturating_sub(offer.get(slot).copied().unwrap_or(0))
        })
        .sum()
}

/// What one coin is worth at these prices, 1 when they have no coin price.
pub fn coin_value(prices: &SitePrices) -> f32 {
    // As `SitePrices::balance` prices any item
    let value =
        TradePricing::get_materials(&ItemDefinitionIdOwned::Simple(COIN_ITEM.into()).as_ref())
            .map_or(0.0, |materials| {
                materials
                    .iter()
                    .map(|(amount, good)| {
                        prices.values.get(good).copied().unwrap_or_default() * amount
                    })
                    .sum()
            });
    if value > 0.0 { value } else { 1.0 }
}

/// `Some(coins)` when the coins in the player's favour are more than the
/// `coins` the merchant has left.
pub fn coin_cap(line: Line, coins: u32) -> Option<u32> {
    match line {
        Line::Favor(favor) if favor > coins => Some(coins),
        _ => None,
    }
}

/// Everything the trade window shows about the balance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Summary {
    pub values: Values,
    pub line: Line,
    /// The merchant's coins left, when the favour is more than them.
    pub coins: Option<u32>,
}

/// The balance of a trade with a merchant, or `None` without prices.
pub fn summary(
    prices: Option<&SitePrices>,
    offers: &[HashMap<InvSlotId, u32>; 2],
    inventories: &[Option<ReducedInventory>; 2],
    me: usize,
) -> Option<Summary> {
    let worth = values(prices, offers, inventories, me)?;
    // In coins, as the item tooltips show prices
    let coin = prices.map_or(1.0, coin_value);
    let values = Values {
        mine: worth.mine / coin,
        theirs: worth.theirs / coin,
    };
    // What is missing is paid in the player's coins, worth `markup` times
    // less to a thief's trader (#31); the favour is paid in the trader's
    let line = match line(values) {
        Line::Short(_) => {
            let markup = prices.map_or(1.0, |prices| prices.markup);
            Line::Short(((values.theirs - values.mine) * markup).ceil() as u32)
        },
        line => line,
    };
    let coins = inventories[1 - me]
        .as_ref()
        .and_then(|merchant| coin_cap(line, coins_left(merchant, &offers[1 - me])));
    Some(Summary {
        values,
        line,
        coins,
    })
}

const SHORT_COLOR: Color = Color::Rgba(0.95, 0.35, 0.3, 1.0);
const FAVOR_COLOR: Color = Color::Rgba(0.45, 0.9, 0.45, 1.0);
const COINS_COLOR: Color = Color::Rgba(1.0, 0.65, 0.2, 1.0);

widget_ids! {
    struct Ids {
        values[],
        line,
        coins,
    }
}

/// Draws a [`Summary`]: the value of each offer on its own line under the
/// offer header, and the balance line centred under the phase text.
#[derive(WidgetCommon)]
pub struct TradeBalance<'a> {
    summary: Summary,
    /// The offer headers: the player's and the merchant's.
    headers: [widget::Id; 2],
    /// The phase text at the top of the window; the balance line goes under
    /// it, so it follows the text whether it has one line or two.
    phase: widget::Id,
    window: widget::Id,
    fonts: &'a Fonts,
    i18n: &'a Localization,
    #[conrod(common_builder)]
    common: widget::CommonBuilder,
}

impl<'a> TradeBalance<'a> {
    pub fn new(
        summary: Summary,
        headers: [widget::Id; 2],
        phase: widget::Id,
        window: widget::Id,
        fonts: &'a Fonts,
        i18n: &'a Localization,
    ) -> Self {
        Self {
            summary,
            headers,
            phase,
            window,
            fonts,
            i18n,
            common: widget::CommonBuilder::default(),
        }
    }
}

pub struct State {
    ids: Ids,
}

impl Widget for TradeBalance<'_> {
    type Event = ();
    type State = State;
    type Style = ();

    fn init_state(&self, id_gen: widget::id::Generator) -> Self::State {
        State {
            ids: Ids::new(id_gen),
        }
    }

    fn style(&self) -> Self::Style {}

    fn update(self, args: widget::UpdateArgs<Self>) -> Self::Event {
        let widget::UpdateArgs { state, ui, .. } = args;
        if state.ids.values.len() < 2 {
            state.update(|s| s.ids.values.resize(2, &mut ui.widget_id_generator()));
        }
        let Values { mine, theirs } = self.summary.values;
        // Each side rounded against the player, as the merchant accepts
        for (i, value) in [coins_down(mine), coins_up(theirs)].into_iter().enumerate() {
            Text::new(&self.i18n.get_msg_ctx(
                "hud-trade-balance-value",
                &i18n::fluent_args! { "value" => value },
            ))
            .down_from(self.headers[i], 2.0)
            .align_left_of(self.headers[i])
            .font_id(self.fonts.cyri.conrod_id)
            .font_size(self.fonts.cyri.scale(14))
            .color(TEXT_COLOR)
            .graphics_for(self.window)
            .set(state.ids.values[i], ui);
        }
        let (text, color) = match self.summary.line {
            Line::Short(value) => (
                self.i18n
                    .get_msg_ctx("hud-trade-balance-short", &i18n::fluent_args! {
                        "value" => value
                    }),
                SHORT_COLOR,
            ),
            Line::Favor(value) => (
                self.i18n
                    .get_msg_ctx("hud-trade-balance-favor", &i18n::fluent_args! {
                        "value" => value
                    }),
                FAVOR_COLOR,
            ),
            Line::Even => (self.i18n.get_msg("hud-trade-balance-even"), TEXT_COLOR),
        };
        Text::new(&text)
            .down_from(self.phase, 6.0)
            .align_middle_x_of(self.window)
            .font_id(self.fonts.cyri.conrod_id)
            .font_size(self.fonts.cyri.scale(16))
            .color(color)
            .graphics_for(self.window)
            .set(state.ids.line, ui);
        if let Some(coins) = self.summary.coins {
            Text::new(&self.i18n.get_msg_ctx(
                "hud-trade-balance-coins",
                &i18n::fluent_args! { "coins" => coins },
            ))
            .right_from(state.ids.line, 6.0)
            .font_id(self.fonts.cyri.conrod_id)
            .font_size(self.fonts.cyri.scale(16))
            .color(COINS_COLOR)
            .graphics_for(self.window)
            .set(state.ids.coins, ui);
        }
    }
}

#[cfg(test)] mod tests;
