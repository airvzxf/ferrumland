use super::{bar_border, bar_rects};
use conrod_core::Rect;

/// The border, in physical pixels, for a given number of pixels per unit.
fn border_px(px_per_unit: f64) -> f64 { bar_border(px_per_unit) * px_per_unit }

#[test]
fn bar_border_is_one_pixel_below_one_pixel_per_unit() {
    // 720 and 800 pixels high with the default scale (relative to 1080).
    for px_per_unit in [720.0 / 1080.0, 800.0 / 1080.0, 0.5] {
        assert!((border_px(px_per_unit) - 1.0).abs() < 1e-9, "{px_per_unit}");
    }
}

#[test]
fn bar_border_is_one_unit_at_one_pixel_per_unit() {
    assert!((bar_border(1.0) - 1.0).abs() < 1e-9);
}

#[test]
fn bar_border_is_a_whole_number_of_pixels_above_one_pixel_per_unit() {
    for (px_per_unit, px) in [(1440.0 / 1080.0, 1.0), (1.5, 2.0), (2.0, 2.0), (3.0, 3.0)] {
        assert!((border_px(px_per_unit) - px).abs() < 1e-9, "{px_per_unit}");
    }
}

#[test]
fn bar_border_falls_back_to_one_unit_on_a_bad_scale() {
    for px_per_unit in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(bar_border(px_per_unit), 1.0, "{px_per_unit}");
    }
}

/// Scales of a window 720, 800, 1080, 1440 and 2160 pixels high with the
/// default scale (relative to 1080).
const SCALES: [f64; 5] = [720.0 / 1080.0, 800.0 / 1080.0, 1.0, 1440.0 / 1080.0, 2.0];

/// Edges of `rect` in pixels, left, right, bottom and top, rounded the way
/// the UI draws them: each edge to the nearest pixel on its own.
fn drawn(rect: Rect, px_per_unit: f64) -> [f64; 4] {
    let (l, r, b, t) = rect.l_r_b_t();
    [l, r, b, t].map(|e| (e * px_per_unit).round())
}

#[test]
fn bar_border_is_drawn_the_same_on_every_side_wherever_the_slot_is() {
    for px_per_unit in SCALES {
        let border = px_per_unit.round().max(1.0);
        for side in [32.0, 40.0, 60.0, 80.0] {
            for i in 0..300 {
                let slot = Rect::from_xy_dim(
                    [
                        -300.0 + f64::from(i) * 2.0371,
                        120.0 - f64::from(i) * 1.0293,
                    ],
                    [side, side],
                );
                for left in [1.0, 0.5, 1.0 / 12.0] {
                    let (frame, fill) = bar_rects(slot, left, px_per_unit);
                    let [fl, fr, fb, ft] = drawn(frame, px_per_unit);
                    let [il, ir, ib, it] = drawn(fill.unwrap(), px_per_unit);
                    let what = format!("scale {px_per_unit}, side {side}, slot {i}, left {left}");
                    assert_eq!(il - fl, border, "left border, {what}");
                    assert_eq!(fb.max(ib) - fb.min(ib), border, "bottom border, {what}");
                    assert_eq!(ft.max(it) - ft.min(it), border, "top border, {what}");
                    if left == 1.0 {
                        assert_eq!(fr - ir, border, "right border, {what}");
                    }
                }
            }
        }
    }
}

#[test]
fn last_point_left_is_at_least_one_pixel_wide() {
    for px_per_unit in SCALES {
        let slot = Rect::from_xy_dim([10.3, -40.7], [32.0, 32.0]);
        let (_, fill) = bar_rects(slot, 1.0 / 27.0, px_per_unit);
        let [l, r, ..] = drawn(fill.unwrap(), px_per_unit);
        assert!(r - l >= 1.0, "scale {px_per_unit}");
    }
}

#[test]
fn nothing_left_draws_no_fill() {
    let slot = Rect::from_xy_dim([0.0, 0.0], [40.0, 40.0]);
    assert!(bar_rects(slot, 0.0, 1.0).1.is_none());
}
