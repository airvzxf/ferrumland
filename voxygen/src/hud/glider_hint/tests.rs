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
