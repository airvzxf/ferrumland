//! Wounded animals flee a bit slower: the lower their health, the slower
//! they run away, so a hunter has a chance to catch up with them.

use common::comp::Body;

#[cfg(test)] mod tests;

/// Flee speed of an animal with no health left, as a share of its usual
/// flee speed. At its flee threshold it still flees at full speed.
pub const SLOWEST: f32 = 0.85;

/// Factor for the flee speed of a creature with `body`, at `health` (a share
/// of its maximum health) and that flees from wounds below `flee_health`.
/// It is 1.0 (no change) for anything that is not an animal, and for an
/// animal above its threshold, such as one fleeing from a noise.
pub fn speed_factor(health: f32, flee_health: f32, body: Option<&Body>) -> f32 {
    if !body.is_some_and(is_animal) || flee_health <= 0.0 || health >= flee_health {
        return 1.0;
    }
    let wound = 1.0 - health.max(0.0) / flee_health;
    1.0 - (1.0 - SLOWEST) * wound
}

fn is_animal(body: &Body) -> bool {
    matches!(
        body,
        Body::QuadrupedSmall(_)
            | Body::QuadrupedMedium(_)
            | Body::QuadrupedLow(_)
            | Body::BirdMedium(_)
            | Body::BirdLarge(_)
            | Body::FishSmall(_)
            | Body::FishMedium(_)
            | Body::Theropod(_)
            | Body::Arthropod(_)
            | Body::Crustacean(_)
    )
}
