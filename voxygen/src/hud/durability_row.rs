//! Row of worn equipment above the right end of the action bar (ferrumland
//! #89).
//!
//! Every equipped item with half its durability or less shows its icon,
//! tinted with its durability colour on a backdrop of the same colour. The
//! middle of the space above the action bar belongs to the health and energy
//! bars and the buffs, so the row starts past the right end of the bar, above
//! the bag button, and grows to the right.

use super::{durability_tint, item_imgs::ItemImgs};
use common::comp::{Inventory, item::item_key::ItemKey};
use conrod_core::{
    Positionable, Sizeable, Widget, WidgetCommon,
    widget::{self, Image, Rectangle},
    widget_ids,
};

/// Side of an item icon.
const ICON: f64 = 20.0;
/// Space between two icons, also the width of the backdrop's border.
const GAP: f64 = 3.0;
/// Distance from the bottom of the window to the bottom of the row: just above
/// the action bar slots.
const BOTTOM: f64 = 53.0;
/// Distance from the middle of the window to the left end of the row: past
/// the right end of the action bar (12 slots of 40 with 3 between them).
const FROM_MIDDLE: f64 = (40.0 * 12.0 + 3.0 * 11.0) / 2.0 + 4.0;
/// Opacity of the backdrop behind each icon.
const BACKDROP_ALPHA: f32 = 0.5;

widget_ids! {
    struct Ids {
        backdrops[],
        icons[],
    }
}

#[derive(WidgetCommon)]
pub struct DurabilityRow<'a> {
    inventory: &'a Inventory,
    item_imgs: &'a ItemImgs,
    #[conrod(common_builder)]
    common: widget::CommonBuilder,
}

impl<'a> DurabilityRow<'a> {
    pub fn new(inventory: &'a Inventory, item_imgs: &'a ItemImgs) -> Self {
        Self {
            inventory,
            item_imgs,
            common: widget::CommonBuilder::default(),
        }
    }
}

pub struct State {
    ids: Ids,
}

impl Widget for DurabilityRow<'_> {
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
        let worn = durability_tint::worn_equipped(self.inventory);
        if state.ids.icons.len() < worn.len() {
            state.update(|s| {
                s.ids
                    .backdrops
                    .resize(worn.len(), &mut ui.widget_id_generator());
                s.ids
                    .icons
                    .resize(worn.len(), &mut ui.widget_id_generator());
            });
        }
        let left = ui.win_w / 2.0 + FROM_MIDDLE;
        for (i, (item, color)) in worn.into_iter().enumerate() {
            let x = left + i as f64 * (ICON + 2.0 * GAP);
            Rectangle::fill_with([ICON + GAP, ICON + GAP], color.alpha(BACKDROP_ALPHA))
                .bottom_left_with_margins_on(ui.window, BOTTOM, x)
                .set(state.ids.backdrops[i], ui);
            let image = self
                .item_imgs
                .img_ids_or_not_found_img(ItemKey::from(item))
                .first()
                .copied();
            if let Some(image) = image {
                Image::new(image)
                    .w_h(ICON, ICON)
                    .middle_of(state.ids.backdrops[i])
                    .color(Some(color))
                    .set(state.ids.icons[i], ui);
            }
        }
    }
}
