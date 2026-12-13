//! Durability drawn on an item slot (nemesis #89): a bar along the bottom of
//! the slot and, when the item is worn, a coloured backdrop behind its icon.

use conrod_core::{
    Color, Positionable, Rect, UiCell, Widget,
    widget::{self, Rectangle},
};

/// Durability of a slot's content.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wear {
    /// Part of the durability left, from 0 to 1: the filled part of the bar.
    pub left: f32,
    /// Colour of the filled part of the bar.
    pub bar: Color,
    /// Colour behind the icon, if any.
    pub backdrop: Option<Color>,
}

/// Gap between the slot's edges and the backdrop, as a fraction of its side:
/// it keeps the slot's frame visible.
const BACKDROP_INSET: f64 = 0.05;
/// Gap between each side of the slot and the bar, as a fraction of its width.
const BAR_SIDE: f64 = 0.1;
/// Gap between the bottom of the slot and the bar, as a fraction of its
/// height.
const BAR_BOTTOM: f64 = 0.08;
/// Height of the bar with its border, as a fraction of the slot's height.
const BAR_HEIGHT: f64 = 0.12;
/// Width of the bar's black border.
const BAR_BORDER: f64 = 1.0;
const BLACK: Color = Color::Rgba(0.0, 0.0, 0.0, 1.0);

impl Wear {
    /// Draws the backdrop, if any, inside the slot `rect` of widget `slot`.
    pub fn set_backdrop(&self, rect: Rect, slot: widget::Id, id: widget::Id, ui: &mut UiCell) {
        let Some(color) = self.backdrop else {
            return;
        };
        let (x, y, w, h) = rect.x_y_w_h();
        let inset = w.min(h) * BACKDROP_INSET;
        Rectangle::fill_with([w - 2.0 * inset, h - 2.0 * inset], color)
            .x_y(x, y)
            .parent(slot)
            .graphics_for(slot)
            .set(id, ui);
    }

    /// Draws the bar along the bottom of the slot `rect` of widget `slot`: a
    /// black bar whose left part, as long as the durability left, has the
    /// bar's colour.
    pub fn set_bar(
        &self,
        rect: Rect,
        slot: widget::Id,
        [frame_id, fill_id]: [widget::Id; 2],
        ui: &mut UiCell,
    ) {
        let (x, y, w, h) = rect.x_y_w_h();
        let bar_w = w * (1.0 - 2.0 * BAR_SIDE);
        let bar_h = (h * BAR_HEIGHT).max(2.0 * BAR_BORDER + 1.0);
        let bar_y = y - h / 2.0 + h * BAR_BOTTOM + bar_h / 2.0;
        Rectangle::fill_with([bar_w, bar_h], BLACK)
            .x_y(x, bar_y)
            .parent(slot)
            .graphics_for(slot)
            .set(frame_id, ui);
        let inner_w = bar_w - 2.0 * BAR_BORDER;
        let fill_w = inner_w * f64::from(self.left.clamp(0.0, 1.0));
        if fill_w > 0.0 {
            Rectangle::fill_with([fill_w, bar_h - 2.0 * BAR_BORDER], self.bar)
                .x_y(x - inner_w / 2.0 + fill_w / 2.0, bar_y)
                .parent(slot)
                .graphics_for(slot)
                .set(fill_id, ui);
        }
    }
}
