use super::*;

#[test]
fn at_a_station_its_recipes_are_listed() {
    assert!(listed(
        Some(SpriteKind::Forge),
        Some(SpriteKind::Forge),
        false
    ));
}

#[test]
fn at_a_station_other_stations_recipes_are_hidden() {
    assert!(!listed(
        Some(SpriteKind::Loom),
        Some(SpriteKind::Forge),
        false
    ));
}

#[test]
fn at_a_station_recipes_made_anywhere_are_hidden() {
    assert!(!listed(None, Some(SpriteKind::Forge), false));
}

#[test]
fn away_from_stations_recipes_made_anywhere_are_listed() {
    assert!(listed(None, None, false));
}

#[test]
fn at_a_station_the_toggle_changes_nothing() {
    assert!(!listed(None, Some(SpriteKind::Forge), true));
    assert!(!listed(
        Some(SpriteKind::Loom),
        Some(SpriteKind::Forge),
        true
    ));
}

#[test]
fn away_from_stations_station_recipes_are_hidden_by_default() {
    assert!(!listed(Some(SpriteKind::Forge), None, false));
}

#[test]
fn away_from_stations_the_toggle_shows_station_recipes() {
    assert!(listed(Some(SpriteKind::Forge), None, true));
    assert!(listed(None, None, true));
}
