//! Durability drawn on an item slot (ferrumland #89): a bar along the bottom of
//! the slot and, when the item is worn, a coloured backdrop behind its icon.

use crate::GlobalState;
use conrod_core::{
    Color, Positionable, Rect, UiCell, Widget,
    widget::{self, Rectangle},
};

#[cfg(test)] mod tests;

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
const BLACK: Color = Color::Rgba(0.0, 0.0, 0.0, 1.0);

/// Physical pixels per UI unit: the UI draws `win_h` units (conrod's window
/// height) over the renderer's height in pixels.
pub fn px_per_unit(global_state: &GlobalState, win_h: f64) -> f64 {
    f64::from(global_state.window.renderer().resolution().y) / win_h
}

/// Width in UI units of the bar's black border: a whole number of physical
/// pixels, at least one. The UI rounds every edge to a pixel on its own, so
/// a border of one unit is drawn 0 or 1 pixel wide when a unit is smaller
/// than a pixel (a window less than 1080 pixels high).
fn bar_border(px_per_unit: f64) -> f64 {
    if px_per_unit.is_finite() && px_per_unit > 0.0 {
        px_per_unit.round().max(1.0) / px_per_unit
    } else {
        1.0
    }
}

/// The bar of the slot `rect` with `left` of the durability left: the black
/// bar and, if anything is left, its filled part. The filled part is at least
/// one border wide, so that the last point left does not vanish.
fn bar_rects(rect: Rect, left: f32, px_per_unit: f64) -> (Rect, Option<Rect>) {
    let (x, y, w, h) = rect.x_y_w_h();
    let border = bar_border(px_per_unit);
    let bar_w = w * (1.0 - 2.0 * BAR_SIDE);
    let bar_h = (h * BAR_HEIGHT).max(3.0 * border);
    let bar_y = y - h / 2.0 + h * BAR_BOTTOM + bar_h / 2.0;
    let frame = Rect::from_xy_dim([x, bar_y], [bar_w, bar_h]);
    let inner_w = bar_w - 2.0 * border;
    let left = f64::from(left.clamp(0.0, 1.0));
    let fill = (left > 0.0).then(|| {
        let fill_w = (inner_w * left).max(border);
        Rect::from_xy_dim([x - inner_w / 2.0 + fill_w / 2.0, bar_y], [
            fill_w,
            bar_h - 2.0 * border,
        ])
    });
    (frame, fill)
}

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
    /// bar's colour. `px_per_unit` comes from [`px_per_unit`].
    pub fn set_bar(
        &self,
        rect: Rect,
        slot: widget::Id,
        [frame_id, fill_id]: [widget::Id; 2],
        px_per_unit: f64,
        ui: &mut UiCell,
    ) {
        let (frame, fill) = bar_rects(rect, self.left, px_per_unit);
        Rectangle::fill_with(frame.dim(), BLACK)
            .xy(frame.xy())
            .parent(slot)
            .graphics_for(slot)
            .set(frame_id, ui);
        if let Some(fill) = fill {
            Rectangle::fill_with(fill.dim(), self.bar)
                .xy(fill.xy())
                .parent(slot)
                .graphics_for(slot)
                .set(fill_id, ui);
        }
    }
}
