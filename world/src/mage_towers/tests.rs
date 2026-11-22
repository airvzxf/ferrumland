use super::*;
use common::spot::SpotProperties;

fn ron_spot(base_structures: &str) -> &'static SpotProperties {
    Box::leak(Box::new(SpotProperties {
        base_structures: base_structures.to_string(),
        freq: 1.0,
        condition: common::spot::SpotCondition::Typical,
        spawn: true,
    }))
}

#[test]
fn the_mage_tower_spot_is_a_mage_tower() {
    assert!(is_mage_tower(&Spot::RonFile(ron_spot(MAGE_TOWER))));
}

#[test]
fn other_spots_are_not_mage_towers() {
    assert!(!is_mage_tower(&Spot::RonFile(ron_spot(
        "spots_general.igloo"
    ))));
    assert!(!is_mage_tower(&Spot::WitchHouse));
    assert!(!is_mage_tower(&Spot::Igloo));
}

#[test]
fn the_spots_manifest_still_names_the_mage_tower() {
    // Upstream renaming the structure would silently empty the map filter.
    assert!(
        common::spot::RON_SPOT_PROPERTIES
            .0
            .iter()
            .any(|p| p.base_structures == MAGE_TOWER)
    );
}

#[test]
fn a_marker_sits_at_the_centre_of_its_chunk() {
    let marker = marker(Vec2::new(3, 5));
    assert_eq!(marker.wpos, Vec2::new(3.0 * 32.0 + 16.0, 5.0 * 32.0 + 16.0));
}

#[test]
fn a_marker_is_shown_by_the_castles_filter() {
    assert_eq!(marker(Vec2::zero()).kind, MarkerKind::Castle);
}

#[test]
fn a_marker_is_labelled_mage_tower() {
    match marker(Vec2::zero()).label {
        Some(Content::Localized { key, .. }) => assert_eq!(key, "hud-map-mage_tower"),
        other => panic!("unexpected label {other:?}"),
    }
}

#[test]
fn a_marker_is_the_same_every_time_it_is_built() {
    assert_eq!(marker(Vec2::new(7, 9)), marker(Vec2::new(7, 9)));
}
