//! Speed boost of the default airship.
//!
//! Airships move at two speeds that must stay in step: the simulated speed
//! used for timetables and unloaded airships ([`super::ship::Body::get_speed`])
//! and the speed a loaded airship reaches from its thrust against quadratic
//! air drag. Terminal velocity grows with the square root of thrust, so the
//! thrust is boosted by the square of the speed boost.

/// Factor applied to the speed of the default airship.
pub const AIRSHIP_SPEED_BOOST: f32 = 1.10;

/// Simulated speed of the default airship, from its base value.
pub fn boosted_speed(base: f32) -> f32 { base * AIRSHIP_SPEED_BOOST }

/// Thrust of the default airship, from its base value, so that its top speed
/// grows by [`AIRSHIP_SPEED_BOOST`].
pub fn boosted_thrust(base: f32) -> f32 { base * AIRSHIP_SPEED_BOOST * AIRSHIP_SPEED_BOOST }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_grows_by_the_boost() {
        assert!((boosted_speed(23.0) - 25.3).abs() < 1e-4);
    }

    #[test]
    fn top_speed_from_thrust_grows_by_the_boost() {
        // Terminal velocity under quadratic drag is proportional to sqrt(thrust).
        let base = 390_000.0_f32;
        let ratio = (boosted_thrust(base) / base).sqrt();
        assert!((ratio - AIRSHIP_SPEED_BOOST).abs() < 1e-5);
    }
}
