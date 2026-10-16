use super::*;

#[test]
fn at_a_station_its_recipes_are_listed() {
    assert!(listed(Some(SpriteKind::Forge), Some(SpriteKind::Forge)));
}

#[test]
fn at_a_station_other_stations_recipes_are_hidden() {
    assert!(!listed(Some(SpriteKind::Loom), Some(SpriteKind::Forge)));
}

#[test]
fn at_a_station_recipes_made_anywhere_are_hidden() {
    assert!(!listed(None, Some(SpriteKind::Forge)));
}

#[test]
fn away_from_stations_recipes_made_anywhere_are_listed() {
    assert!(listed(None, None));
}
