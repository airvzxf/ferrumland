use super::*;
use crate::layer::scatter::TREE_FACT;

/// Moonbell's highest density before it was made rare.
const OLD_MOONBELL_DENSITY: f32 = 3.0e-3;

/// The climate where Moonbell grows best.
fn ideal_density() -> f32 { moonbell_density(CONFIG.snow_temp - 0.2, CONFIG.forest_hum) }

/// Frostwood's highest density: its scatter config gives `TREE_FACT * 0.5`
/// in the densest forest.
fn frostwood_density() -> f32 { TREE_FACT * 0.5 }

#[test]
fn the_ideal_climate_reaches_the_highest_density() {
    assert_eq!(ideal_density(), MOONBELL_DENSITY);
}

#[test]
fn moonbell_is_much_rarer_than_before() {
    assert!(ideal_density() > 0.0);
    assert!(ideal_density() <= OLD_MOONBELL_DENSITY / 2.0);
}

/// Only grass inside Moonbell's patches can grow it, so its highest density
/// must be well above Frostwood's for the world to hold as many of each. The
/// band comes from `count_sprites 4` (65 536 chunks of the default world);
/// count again if this test fails.
#[test]
fn at_their_best_moonbell_is_denser_than_frostwood_to_match_its_world_count() {
    let ratio = ideal_density() / frostwood_density();
    assert!((12.0..=20.0).contains(&ratio), "ratio {ratio}");
}

#[test]
fn warm_or_dry_columns_grow_no_moonbell() {
    assert_eq!(
        moonbell_density(CONFIG.snow_temp + 0.4, CONFIG.forest_hum),
        0.0
    );
    assert_eq!(
        moonbell_density(CONFIG.snow_temp - 0.2, CONFIG.forest_hum - 0.6),
        0.0
    );
}
