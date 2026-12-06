//! Cap on the knockback that flying creatures receive.
//!
//! Light flyers (birds, bats) get knocked back so hard that they shoot out of
//! reach of melee attacks. The impulse they receive is capped to a speed that
//! keeps them close to the attacker. Other bodies are not affected.

use vek::Vec3;

/// Maximum speed change (m/s) a knockback can give to a flying body.
pub const MAX_FLYER_KNOCKBACK: f32 = 7.0;

/// Returns `impulse` with its magnitude capped to [`MAX_FLYER_KNOCKBACK`]
/// when the body can fly; the direction is kept. Non-flyers are unchanged.
pub fn cap_flyer_impulse(impulse: Vec3<f32>, flies: bool) -> Vec3<f32> {
    let magnitude = impulse.magnitude();
    if flies && magnitude > MAX_FLYER_KNOCKBACK {
        impulse * (MAX_FLYER_KNOCKBACK / magnitude)
    } else {
        impulse
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_strong_impulse_on_flyers() {
        let capped = cap_flyer_impulse(Vec3::new(0.0, 20.0, 15.0), true);
        assert!((capped.magnitude() - MAX_FLYER_KNOCKBACK).abs() < 1e-4);
    }

    #[test]
    fn keeps_direction() {
        let impulse = Vec3::new(3.0, -12.0, 9.0);
        let capped = cap_flyer_impulse(impulse, true);
        let cos = capped.normalized().dot(impulse.normalized());
        assert!((cos - 1.0).abs() < 1e-5);
    }

    #[test]
    fn leaves_weak_impulse_alone() {
        let impulse = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(cap_flyer_impulse(impulse, true), impulse);
    }

    #[test]
    fn leaves_non_flyers_alone() {
        let impulse = Vec3::new(0.0, 20.0, 15.0);
        assert_eq!(cap_flyer_impulse(impulse, false), impulse);
    }
}
