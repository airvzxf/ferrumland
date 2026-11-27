use super::*;
use common::{
    comp::Content,
    map_airships::{AirshipPos, AirshipRoute, DockRamp},
};

const HALF: Vec2<f32> = Vec2::new(100.0, 100.0);

fn v(x: f32, y: f32) -> Vec2<f32> { Vec2::new(x, y) }

#[test]
fn a_leg_inside_the_map_is_drawn_whole() {
    assert_eq!(
        solid(v(-50.0, 0.0), v(50.0, 0.0), HALF),
        Some((v(-50.0, 0.0), v(50.0, 0.0)))
    );
}

#[test]
fn a_leg_crossing_the_edge_stops_at_the_edge() {
    assert_eq!(
        solid(v(0.0, 0.0), v(300.0, 0.0), HALF),
        Some((v(0.0, 0.0), v(100.0, 0.0)))
    );
    assert_eq!(
        solid(v(0.0, -300.0), v(0.0, 300.0), HALF),
        Some((v(0.0, -100.0), v(0.0, 100.0)))
    );
}

#[test]
fn a_leg_outside_the_map_is_not_drawn() {
    assert_eq!(solid(v(200.0, 0.0), v(300.0, 50.0), HALF), None);
    assert!(dashed(v(200.0, 0.0), v(300.0, 50.0), HALF).is_empty());
}

#[test]
fn dashes_alternate_with_gaps_from_the_start_of_the_leg() {
    let dashes = dashed(v(0.0, 0.0), v(20.0, 0.0), HALF);
    let period = DASH + GAP;
    assert_eq!(dashes, vec![
        (v(0.0, 0.0), v(DASH, 0.0)),
        (v(period, 0.0), v(period + DASH, 0.0)),
    ]);
}

#[test]
fn dashes_keep_their_place_when_the_leg_starts_off_the_map() {
    // The leg starts 3 dash periods left of the edge
    let period = DASH + GAP;
    let start = -100.0 - 3.0 * period - 2.0;
    let dashes = dashed(v(start, 0.0), v(-100.0 + 2.0 * period, 0.0), HALF);
    // 2 units of the 4th dash are left of the edge: it is cut there
    assert_eq!(dashes[0].0, v(-100.0, 0.0));
    assert!((dashes[0].1.x - (start + 3.0 * period + DASH)).abs() < 1e-3);
    assert!((dashes[1].0.x - (start + 4.0 * period)).abs() < 1e-3);
}

#[test]
fn routes_get_different_colours() {
    assert_ne!(route_color(0), route_color(1));
    assert_eq!(route_color(0), route_color(ROUTE_COLORS.len()));
}

#[test]
fn the_label_rounds_up_to_whole_minutes() {
    assert_eq!(label(false, Some(61)), Some(Label::Minutes(2)));
    assert_eq!(label(false, Some(120)), Some(Label::Minutes(2)));
    assert_eq!(label(false, Some(5)), Some(Label::Minutes(1)));
    assert_eq!(label(false, Some(0)), Some(Label::Minutes(1)));
}

#[test]
fn a_docked_airship_says_so_and_an_unknown_one_says_nothing() {
    assert_eq!(label(true, None), Some(Label::Docked));
    assert_eq!(label(false, None), None);
}

#[test]
fn a_dock_takes_the_name_of_the_closest_town() {
    let town = |x: f32, name: &str| {
        Marker::at(v(x, 0.0))
            .with_kind(MarkerKind::Town)
            .with_label(Content::Plain(name.into()))
    };
    let markers = [
        town(300.0, "Far"),
        town(50.0, "Near"),
        Marker::at(v(0.0, 0.0)).with_kind(MarkerKind::Cave),
        town(1000.0, "Too far"),
    ];
    let name = dock_town(v(0.0, 0.0), markers.iter()).and_then(|m| m.label.clone());
    assert_eq!(name, Some(Content::Plain("Near".into())));
    assert!(dock_town(v(5000.0, 0.0), markers.iter()).is_none());
}

fn ship(route: u16, leg: u16, docked: bool) -> AirshipPos {
    AirshipPos {
        route,
        leg,
        wpos: Vec2::zero(),
        docked,
        eta_secs: None,
        ramp: DockRamp::North,
    }
}

#[test]
fn the_leg_of_the_hovered_airship_is_solid_and_the_rest_dashed() {
    // A triangle; leg 1 flies from dock 0 to dock 1
    let map = AirshipMap {
        routes: vec![AirshipRoute {
            docks: vec![v(0.0, 0.0), v(50.0, 0.0), v(0.0, 50.0)],
        }],
        ships: vec![ship(0, 1, false), ship(0, 2, false)],
    };
    let pieces = route_pieces(&map, |p| p, HALF, Some(&map.ships[0]));
    let solid = pieces.iter().filter(|p| p.solid).collect::<Vec<_>>();
    assert_eq!(solid.len(), 1);
    assert_eq!((solid[0].from, solid[0].to), (v(0.0, 0.0), v(50.0, 0.0)));
    // The two other legs are dashed
    assert!(pieces.iter().filter(|p| !p.solid).count() > 2);
}

#[test]
fn a_docked_airship_leaves_its_whole_route_dashed() {
    let map = AirshipMap {
        routes: vec![AirshipRoute {
            docks: vec![v(0.0, 0.0), v(50.0, 0.0)],
        }],
        ships: vec![ship(0, 1, true)],
    };
    let pieces = route_pieces(&map, |p| p, HALF, Some(&map.ships[0]));
    assert!(pieces.iter().all(|p| !p.solid && p.route == 0));
}

#[test]
fn without_the_mouse_on_an_airship_every_route_is_dashed() {
    let map = AirshipMap {
        routes: vec![AirshipRoute {
            docks: vec![v(0.0, 0.0), v(50.0, 0.0)],
        }],
        ships: vec![ship(0, 1, false), ship(0, 0, false)],
    };
    assert!(
        route_pieces(&map, |p| p, HALF, None)
            .iter()
            .all(|p| !p.solid)
    );
}
