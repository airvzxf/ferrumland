//! How often Moonbell grows on the surface.
//!
//! Moonbell is a high tier plant: where it grows best it is only about twice
//! as dense as Frostwood logs where they grow best, so it cannot be gathered
//! everywhere and sold with no effort. Count both in a world with the
//! `count_sprites` example after any change.

use crate::{CONFIG, util::close};

/// The highest chance that a grass column grows a Moonbell: in a cold, humid
/// forest, inside one of its patches. Caves and caverns grow their own
/// Moonbell and do not use it.
pub const MOONBELL_DENSITY: f32 = 1.2e-4;

/// The chance that a grass column with this temperature and humidity grows a
/// Moonbell, inside one of its patches (outside them it never grows).
pub fn moonbell_density(temp: f32, humidity: f32) -> f32 {
    close(temp, CONFIG.snow_temp - 0.2, 0.4).min(close(humidity, CONFIG.forest_hum, 0.5))
        * MOONBELL_DENSITY
}

#[cfg(test)] mod tests;
