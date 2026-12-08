//! How often Moonbell grows on the surface.
//!
//! Moonbell is a high tier plant, so it cannot grow everywhere and be sold
//! with no effort: in the whole world there are as many Moonbells as Frostwood
//! logs, or a few more. It only grows on grass inside its patches, so where it
//! does grow it is much denser than Frostwood. Count both in a world with the
//! `count_sprites` example after any change.

use crate::{CONFIG, util::close};

/// The highest chance that a grass column grows a Moonbell: in a cold, humid
/// forest, inside one of its patches. Caves and caverns grow their own
/// Moonbell and do not use it.
pub const MOONBELL_DENSITY: f32 = 1.15e-3;

/// The chance that a grass column with this temperature and humidity grows a
/// Moonbell, inside one of its patches (outside them it never grows).
pub fn moonbell_density(temp: f32, humidity: f32) -> f32 {
    close(temp, CONFIG.snow_temp - 0.2, 0.4).min(close(humidity, CONFIG.forest_hum, 0.5))
        * MOONBELL_DENSITY
}

#[cfg(test)] mod tests;
