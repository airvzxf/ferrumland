//! Letting go of a wall (ferrumland #80).
//!
//! The crouch key lets go of a wall while climbing. The character then drops
//! straight down instead of keeping the push that held it against the wall.

use vek::Vec3;

/// Velocity right after letting go of a wall: no sideways speed and no climb
/// speed, so the character drops straight down. A fall already under way
/// keeps its speed.
pub fn released_velocity(vel: Vec3<f32>) -> Vec3<f32> { Vec3::new(0.0, 0.0, vel.z.min(0.0)) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letting_go_drops_the_sideways_push() {
        let vel = released_velocity(Vec3::new(3.0, -2.0, 0.0));
        assert_eq!(vel, Vec3::zero());
    }

    #[test]
    fn letting_go_drops_the_climb_speed() {
        let vel = released_velocity(Vec3::new(0.5, 0.5, 4.0));
        assert_eq!(vel, Vec3::zero());
    }

    #[test]
    fn letting_go_keeps_a_fall_under_way() {
        let vel = released_velocity(Vec3::new(1.0, 1.0, -6.0));
        assert_eq!(vel, Vec3::new(0.0, 0.0, -6.0));
    }
}
