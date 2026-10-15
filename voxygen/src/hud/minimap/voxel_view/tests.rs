use super::*;

#[test]
fn zoomed_in_view_uses_the_whole_requested_area() {
    let view = voxel_view(Vec2::new(5.0, 7.0), 64.0);
    assert_eq!(view.src_side, 64.0);
    assert_eq!(view.scale, 1.0);
}

#[test]
fn zoomed_out_view_is_cropped_to_the_square_around_the_player() {
    let view = voxel_view(Vec2::new(5.0, 7.0), 512.0);
    assert_eq!(view.src_side, 2.0 * RADIUS);
    assert_eq!(view.scale, 256.0 / 512.0);
}

#[test]
fn three_steps_out_from_the_closest_zoom_the_square_is_complete() {
    // The closest zoom shows one chunk (32 blocks); each `-` doubles it.
    let view = voxel_view(Vec2::new(31.0, 31.0), 32.0 * 2.0_f64.powi(3));
    assert_eq!(view.scale, 1.0);
}

#[test]
fn the_player_is_at_the_centre_of_the_view() {
    // Columns grow eastwards; rows are flipped, so north is up.
    let view = voxel_view(Vec2::new(5.0, 7.0), 512.0);
    assert_eq!(view.src_center, [165.0, 153.0]);
}

#[test]
fn the_cropped_view_stays_inside_the_image_anywhere_in_a_chunk() {
    for x in 0..32 {
        for y in 0..32 {
            let view = voxel_view(Vec2::new(x as f64 + 0.99, y as f64 + 0.99), 4096.0);
            let half = view.src_side / 2.0;
            for c in view.src_center {
                assert!(c - half >= 0.0 && c + half <= SIDE, "x {x} y {y}: {view:?}");
            }
        }
    }
}
