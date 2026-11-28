//! Repair prices in the crafting window (nemesis #30): what repairing the
//! selected item, the equipped items or everything costs, and the coins left
//! afterwards. The prices come from `common::comp::inventory::repair_cost`,
//! the same functions the server charges with (#29).

use super::TEXT_COLOR;
use crate::ui::fonts::Fonts;
use conrod_core::{
    Color, Colorable, Positionable, Widget, WidgetCommon,
    widget::{self, Text},
    widget_ids,
};
use i18n::Localization;

const SHORT_COLOR: Color = Color::Rgba(0.9, 0.3, 0.3, 1.0);

/// Coins after paying a repair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    /// Coins that will be left.
    Left(u64),
    /// Coins missing to pay the whole price.
    Short(u64),
}

pub fn after(coins: u64, cost: u32) -> After {
    let cost = u64::from(cost);
    if coins >= cost {
        After::Left(coins - cost)
    } else {
        After::Short(cost - coins)
    }
}

widget_ids! {
    pub struct Ids {
        costs[],
        afters[],
    }
}

/// Draws the price and the coins left for the selected item (under its
/// slot) and for the Equipped and All buttons (left and right of each).
#[derive(WidgetCommon)]
pub struct RepairCost<'a> {
    coins: u64,
    /// Selected item, equipped items, everything.
    costs: [u32; 3],
    slot: widget::Id,
    buttons: [widget::Id; 2],
    parent: widget::Id,
    fonts: &'a Fonts,
    i18n: &'a Localization,
    #[conrod(common_builder)]
    common: widget::CommonBuilder,
}

impl<'a> RepairCost<'a> {
    pub fn new(
        coins: u64,
        costs: [u32; 3],
        slot: widget::Id,
        buttons: [widget::Id; 2],
        parent: widget::Id,
        fonts: &'a Fonts,
        i18n: &'a Localization,
    ) -> Self {
        Self {
            coins,
            costs,
            slot,
            buttons,
            parent,
            fonts,
            i18n,
            common: widget::CommonBuilder::default(),
        }
    }

    fn texts(&self, cost: u32) -> (String, String, Color) {
        let cost_text = self
            .i18n
            .get_msg_ctx("hud-repair-cost", &i18n::fluent_args! { "value" => cost });
        let (after_text, color) = match after(self.coins, cost) {
            After::Left(v) => (
                self.i18n
                    .get_msg_ctx("hud-repair-left", &i18n::fluent_args! { "value" => v }),
                TEXT_COLOR,
            ),
            After::Short(v) => (
                self.i18n
                    .get_msg_ctx("hud-repair-short", &i18n::fluent_args! { "value" => v }),
                SHORT_COLOR,
            ),
        };
        (cost_text.into_owned(), after_text.into_owned(), color)
    }
}

pub struct State {
    ids: Ids,
}

impl Widget for RepairCost<'_> {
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
        if state.ids.costs.len() < 3 {
            state.update(|s| {
                s.ids.costs.resize(3, &mut ui.widget_id_generator());
                s.ids.afters.resize(3, &mut ui.widget_id_generator());
            });
        }
        let font = self.fonts.cyri.conrod_id;
        for (i, cost) in self.costs.into_iter().enumerate() {
            if cost == 0 {
                continue;
            }
            let (cost_text, after_text, color) = self.texts(cost);
            let (cost_id, after_id) = (state.ids.costs[i], state.ids.afters[i]);
            if i == 0 {
                // Selected item: two lines under the slot
                Text::new(&cost_text)
                    .down_from(self.slot, 4.0)
                    .align_middle_x_of(self.slot)
                    .font_id(font)
                    .font_size(self.fonts.cyri.scale(12))
                    .color(TEXT_COLOR)
                    .parent(self.parent)
                    .graphics_for(self.parent)
                    .set(cost_id, ui);
                Text::new(&after_text)
                    .down_from(cost_id, 2.0)
                    .align_middle_x_of(self.slot)
                    .font_id(font)
                    .font_size(self.fonts.cyri.scale(12))
                    .color(color)
                    .parent(self.parent)
                    .graphics_for(self.parent)
                    .set(after_id, ui);
            } else {
                // Equipped / All: price on the left, coins left on the right
                let button = self.buttons[i - 1];
                Text::new(&cost_text)
                    .left_from(button, 6.0)
                    .align_middle_y_of(button)
                    .font_id(font)
                    .font_size(self.fonts.cyri.scale(11))
                    .color(TEXT_COLOR)
                    .parent(self.parent)
                    .graphics_for(self.parent)
                    .set(cost_id, ui);
                Text::new(&after_text)
                    .right_from(button, 6.0)
                    .align_middle_y_of(button)
                    .font_id(font)
                    .font_size(self.fonts.cyri.scale(11))
                    .color(color)
                    .parent(self.parent)
                    .graphics_for(self.parent)
                    .set(after_id, ui);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coins_left_after_paying() {
        assert_eq!(after(1000, 150), After::Left(850));
        assert_eq!(after(150, 150), After::Left(0));
    }

    #[test]
    fn coins_missing_when_not_enough() {
        assert_eq!(after(100, 150), After::Short(50));
        assert_eq!(after(0, 20), After::Short(20));
    }
}
