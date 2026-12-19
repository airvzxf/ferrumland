use super::*;
use common::comp::{humanoid, quadruped_medium};

const FLEE_HEALTH: f32 = 0.4;

fn deer() -> Body { Body::QuadrupedMedium(quadruped_medium::Body::random()) }

fn close(a: f32, b: f32) -> bool { (a - b).abs() < 1e-5 }

#[test]
fn healthy_animal_flees_at_full_speed() {
    assert_eq!(speed_factor(1.0, FLEE_HEALTH, Some(&deer())), 1.0);
}

#[test]
fn animal_at_its_threshold_flees_at_full_speed() {
    assert_eq!(speed_factor(FLEE_HEALTH, FLEE_HEALTH, Some(&deer())), 1.0);
}

#[test]
fn dying_animal_flees_at_the_slowest_speed() {
    assert!(close(
        speed_factor(0.0, FLEE_HEALTH, Some(&deer())),
        SLOWEST
    ));
    assert!(close(
        speed_factor(-0.1, FLEE_HEALTH, Some(&deer())),
        SLOWEST
    ));
}

#[test]
fn slowdown_grows_with_the_wound() {
    assert!(close(speed_factor(0.2, FLEE_HEALTH, Some(&deer())), 0.925));
}

#[test]
fn animals_that_never_flee_keep_their_speed() {
    assert_eq!(speed_factor(0.0, 0.0, Some(&deer())), 1.0);
    assert_eq!(speed_factor(-0.1, 0.0, Some(&deer())), 1.0);
}

#[test]
fn humanoids_and_unknown_bodies_keep_their_speed() {
    let human = Body::Humanoid(humanoid::Body::random());
    assert_eq!(speed_factor(0.0, FLEE_HEALTH, Some(&human)), 1.0);
    assert_eq!(speed_factor(0.0, FLEE_HEALTH, None), 1.0);
}
