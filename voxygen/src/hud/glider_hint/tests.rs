use super::*;
use common::{
    comp::{
        Ori, Vel,
        fluid_dynamics::{lift_coefficient, zero_lift_drag_coefficient},
    },
    states::glide,
};
use std::f32::consts::PI;
use vek::Vec3;

fn deg(d: f32) -> f32 { d.to_radians() }

/// The player's glider: `glide::Data::new(scale * 4.5, scale, ..)` with scale
/// 1 (`common/src/comp/ability.rs`).
fn glider() -> glide::Data { glide::Data::new(4.5, 1.0, Ori::default()) }

fn air() -> Fluid {
    Fluid::Air {
        vel: Vel(Vec3::zero()),
        elevation: 0.0,
    }
}

#[test]
fn past_the_stall_angle_it_asks_to_recover() {
    assert_eq!(hint(deg(19.0)), Some(Hint::Stall));
    assert_eq!(hint(deg(60.0)), Some(Hint::Stall));
}

#[test]
fn close_to_the_stall_angle_it_asks_for_the_nose_down() {
    assert_eq!(hint(deg(15.0)), Some(Hint::NoseDown));
}

#[test]
fn in_the_efficient_band_it_shows_nothing() {
    assert_eq!(hint(deg(5.0)), None);
    assert_eq!(hint(deg(8.0)), None);
    assert_eq!(hint(deg(13.0)), None);
}

#[test]
fn diving_it_asks_for_the_nose_up() {
    assert_eq!(hint(deg(3.0)), Some(Hint::NoseUp));
    assert_eq!(hint(0.0), Some(Hint::NoseUp));
    assert_eq!(hint(deg(-20.0)), Some(Hint::NoseUp));
}

#[test]
fn the_stall_angle_is_where_the_lift_model_drops() {
    let ar = glider().aspect_ratio;
    let before = lift_coefficient(ar, STALL_ANGLE - 0.001);
    let after = lift_coefficient(ar, STALL_ANGLE + 0.001);
    assert!(after < before * 0.8, "lift {before} -> {after}");
}

#[test]
fn the_best_glide_angle_falls_inside_the_level_band() {
    // Same wing model as `Body::aerodynamic_forces` (`fluid_dynamics.rs`).
    let ar = glider().aspect_ratio;
    let e = 1.78 * (1.0 - 0.045 * ar.powf(0.68)) - 0.64;
    let ratio = |aoa: f32| {
        let c_l = lift_coefficient(ar, aoa);
        c_l / (zero_lift_drag_coefficient() + c_l.powi(2) / (PI * e * ar))
    };
    let best = (1..180)
        .map(|i| i as f32 * STALL_ANGLE / 180.0)
        .max_by(|a, b| ratio(*a).total_cmp(&ratio(*b)))
        .unwrap();
    assert!(
        best > LOW_ANGLE && best < HIGH_ANGLE,
        "best glide at {} deg",
        best.to_degrees()
    );
}

#[test]
fn without_gliding_there_is_no_angle() {
    let state = CharacterState::Idle(Default::default());
    let vel = Vel(Vec3::new(0.0, 20.0, 0.0));
    assert_eq!(angle_of_attack(&state, Some(air()), Some(vel)), None);
}

#[test]
fn without_air_or_speed_there_is_no_angle() {
    let state = CharacterState::Glide(glider());
    let vel = Vel(Vec3::new(0.0, 20.0, 0.0));
    assert_eq!(angle_of_attack(&state, None, Some(vel)), None);
    assert_eq!(angle_of_attack(&state, Some(air()), None), None);
    let still = Vel(Vec3::new(0.0, 0.3, 0.0));
    assert_eq!(angle_of_attack(&state, Some(air()), Some(still)), None);
}

#[test]
fn sinking_while_flying_level_is_a_positive_angle() {
    // Facing +y (the default orientation), moving forward and down: the air
    // hits the wing from below.
    let state = CharacterState::Glide(glider());
    let vel = Vel(Vec3::new(0.0, 20.0, -3.0));
    let aoa = angle_of_attack(&state, Some(air()), Some(vel)).unwrap();
    assert!((aoa - (3.0f32 / 20.0).atan()).abs() < 0.01, "aoa {aoa}");
}

#[test]
fn diving_nose_first_is_a_zero_angle() {
    let state = CharacterState::Glide(glider());
    let vel = Vel(Vec3::new(0.0, 20.0, 0.0));
    let aoa = angle_of_attack(&state, Some(air()), Some(vel)).unwrap();
    assert!(aoa.abs() < 0.01, "aoa {aoa}");
}

/// The glider faces +y (the default orientation), so +x is its right.
fn slip_of(vel: Vec3<f32>) -> Option<f32> {
    sideslip(
        &CharacterState::Glide(glider()),
        Some(air()),
        Some(Vel(vel)),
    )
}

#[test]
fn a_small_slip_shows_no_side_arrow() {
    assert_eq!(turn(deg(15.0)), None);
    assert_eq!(turn(deg(-15.0)), None);
    assert_eq!(turn(0.0), None);
}

#[test]
fn past_the_turn_angle_it_asks_to_turn_towards_the_air() {
    assert_eq!(turn(deg(25.0)), Some(Turn::Right));
    assert_eq!(turn(deg(-25.0)), Some(Turn::Left));
    assert_eq!(turn(deg(120.0)), Some(Turn::Right));
}

#[test]
fn flying_where_the_nose_points_is_no_slip() {
    let slip = slip_of(Vec3::new(0.0, 20.0, -3.0)).unwrap();
    assert!(slip.abs() < 0.01, "slip {slip}");
}

#[test]
fn drifting_right_of_the_nose_is_a_positive_slip() {
    let slip = slip_of(Vec3::new(10.0, 10.0, -2.0)).unwrap();
    assert!((slip - deg(45.0)).abs() < 0.01, "slip {slip}");
    let slip = slip_of(Vec3::new(-10.0, 10.0, -2.0)).unwrap();
    assert!((slip + deg(45.0)).abs() < 0.01, "slip {slip}");
}

#[test]
fn with_the_air_from_behind_it_points_the_shortest_turn() {
    // Falling backwards, a little to the right of the tail
    let slip = slip_of(Vec3::new(1.0, -10.0, -15.0)).unwrap();
    assert!(slip > deg(170.0), "slip {slip}");
    assert_eq!(turn(slip), Some(Turn::Right));
    let slip = slip_of(Vec3::new(-1.0, -10.0, -15.0)).unwrap();
    assert_eq!(turn(slip), Some(Turn::Left));
}

#[test]
fn falling_straight_down_or_not_gliding_has_no_slip() {
    assert_eq!(slip_of(Vec3::new(0.3, 0.3, -20.0)), None);
    let idle = CharacterState::Idle(Default::default());
    let vel = Vel(Vec3::new(10.0, 10.0, 0.0));
    assert_eq!(sideslip(&idle, Some(air()), Some(vel)), None);
    let state = CharacterState::Glide(glider());
    assert_eq!(sideslip(&state, None, Some(vel)), None);
}

/// The wing ignores the air along its span (`fluid_dynamics::angle_of_attack`),
/// so a slip `slip` raises the angle of attack of a glide at `aoa`.
fn slipped_aoa(aoa: f32, slip: f32) -> f32 {
    let speed = 20.0;
    let vel = Vel(Vec3::new(
        speed * slip.sin(),
        speed * slip.cos(),
        -speed * aoa.tan(),
    ));
    angle_of_attack(&CharacterState::Glide(glider()), Some(air()), Some(vel)).unwrap()
}

#[test]
fn below_the_turn_angle_the_best_glide_stays_in_its_band() {
    let aoa = slipped_aoa(deg(8.0), SIDE_ANGLE);
    assert!(
        aoa > LOW_ANGLE && aoa < HIGH_ANGLE,
        "aoa {}",
        aoa.to_degrees()
    );
    // Less than a degree off
    assert!(aoa - deg(8.0) < deg(1.0), "aoa {}", aoa.to_degrees());
}

#[test]
fn a_slip_well_past_the_turn_angle_pushes_the_best_glide_out_of_its_band() {
    let aoa = slipped_aoa(deg(8.0), deg(60.0));
    assert!(aoa > HIGH_ANGLE, "aoa {}", aoa.to_degrees());
}
