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
    assert_eq!(label(false, Some(61), None), Some(Label::Minutes(2)));
    assert_eq!(label(false, Some(120), None), Some(Label::Minutes(2)));
    assert_eq!(label(false, Some(5), None), Some(Label::Minutes(1)));
    assert_eq!(label(false, Some(0), None), Some(Label::Minutes(1)));
}

#[test]
fn a_docked_airship_says_so_and_an_unknown_one_says_nothing() {
    assert_eq!(label(true, None, None), Some(Label::Docked));
    assert_eq!(label(false, None, None), None);
}

#[test]
fn a_docked_airship_counts_down_to_its_departure() {
    assert_eq!(
        label(true, None, Some(95)),
        Some(Label::Departs {
            minutes: 1,
            seconds: 35
        })
    );
    assert_eq!(
        label(true, None, Some(0)),
        Some(Label::Departs {
            minutes: 0,
            seconds: 0
        })
    );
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

fn ship(id: u64, route: u16, leg: u16, docked: bool) -> AirshipPos {
    AirshipPos {
        id,
        route,
        leg,
        wpos: Vec2::zero(),
        docked,
        eta_secs: None,
        depart_secs: None,
        ramp: DockRamp::North,
    }
}

/// A triangle: leg `i` flies from dock `i - 1` to dock `i`.
fn triangle(ships: Vec<AirshipPos>) -> AirshipMap {
    AirshipMap {
        routes: vec![AirshipRoute {
            docks: vec![v(0.0, 0.0), v(50.0, 0.0), v(0.0, 50.0)],
        }],
        ships,
    }
}

fn solid_ends(pieces: &[Piece]) -> Vec<(Vec2<f32>, Vec2<f32>)> {
    pieces
        .iter()
        .filter(|p| p.solid)
        .map(|p| (p.from, p.to))
        .collect()
}

#[test]
fn a_flying_airship_heads_along_its_leg() {
    assert_eq!(heading_leg(&ship(1, 0, 1, false), 3), 1);
}

#[test]
fn a_docked_airship_heads_along_the_leg_it_leaves_by() {
    // Docked at dock 1, it leaves by leg 2 (dock 1 to dock 2)
    assert_eq!(heading_leg(&ship(1, 0, 1, true), 3), 2);
    // At the last dock it leaves by the first leg
    assert_eq!(heading_leg(&ship(1, 0, 2, true), 3), 0);
}

#[test]
fn a_click_picks_an_airship_like_a_radio_button() {
    assert_eq!(click(None, 5), Some(5));
    // Again on the same one: dropped
    assert_eq!(click(Some(5), 5), None);
    // On another one: the pick moves to it
    assert_eq!(click(Some(5), 9), Some(9));
}

#[test]
fn the_pick_stays_while_its_airship_is_sent_and_goes_when_it_is_not() {
    let map = triangle(vec![ship(5, 0, 1, false), ship(9, 0, 2, false)]);
    assert_eq!(keep(Some(9), &map), Some(9));
    assert_eq!(keep(Some(7), &map), None);
    assert_eq!(keep(None, &map), None);
}

#[test]
fn the_leg_of_the_hovered_airship_is_solid_and_the_rest_dashed() {
    let map = triangle(vec![ship(5, 0, 1, false), ship(9, 0, 2, false)]);
    let legs = solid_legs(&map, None, Some(5));
    let pieces = route_pieces(&map, |p| p, HALF, &legs, &None);
    assert_eq!(solid_ends(&pieces), vec![(v(0.0, 0.0), v(50.0, 0.0))]);
    // The two other legs are dashed
    assert!(pieces.iter().filter(|p| !p.solid).count() > 2);
}

#[test]
fn a_docked_airship_shows_the_leg_it_leaves_by() {
    // Docked at dock 1: the solid leg goes from dock 1 to dock 2
    let map = triangle(vec![ship(5, 0, 1, true)]);
    let legs = solid_legs(&map, None, Some(5));
    assert_eq!(legs, vec![(0, 2)]);
    let pieces = route_pieces(&map, |p| p, HALF, &legs, &None);
    assert_eq!(solid_ends(&pieces), vec![(v(50.0, 0.0), v(0.0, 50.0))]);
}

#[test]
fn the_picked_airship_keeps_its_leg_solid_without_the_mouse() {
    let map = triangle(vec![ship(5, 0, 1, false), ship(9, 0, 2, false)]);
    assert_eq!(solid_legs(&map, Some(9), None), vec![(0, 2)]);
}

#[test]
fn the_pick_follows_its_airship_to_the_next_leg() {
    let before = triangle(vec![ship(5, 0, 1, false), ship(9, 0, 2, false)]);
    let after = triangle(vec![ship(9, 0, 0, false), ship(5, 0, 1, false)]);
    assert_eq!(solid_legs(&before, Some(9), None), vec![(0, 2)]);
    // Airship 9 is now first in the list and flies leg 0
    assert_eq!(solid_legs(&after, Some(9), None), vec![(0, 0)]);
}

#[test]
fn hovering_another_airship_while_one_is_picked_shows_both_legs() {
    let map = triangle(vec![ship(5, 0, 1, false), ship(9, 0, 2, false)]);
    assert_eq!(solid_legs(&map, Some(9), Some(5)), vec![(0, 2), (0, 1)]);
    // Hovering the picked one shows its leg once
    assert_eq!(solid_legs(&map, Some(9), Some(9)), vec![(0, 2)]);
}

#[test]
fn without_a_pick_or_the_mouse_on_an_airship_every_route_is_dashed() {
    let map = triangle(vec![ship(5, 0, 1, false), ship(9, 0, 0, false)]);
    let legs = solid_legs(&map, None, None);
    assert!(legs.is_empty());
    assert!(
        route_pieces(&map, |p| p, HALF, &legs, &None)
            .iter()
            .all(|p| !p.solid)
    );
}

/// Two routes: A-B-C and C-D. Leg `i` flies from dock `i - 1` to dock `i`.
fn two_routes() -> Vec<Vec<Option<SiteId>>> {
    vec![vec![Some(1), Some(2), Some(3)], vec![Some(3), Some(4)]]
}

fn picked(sites: &[SiteId]) -> HashSet<SiteId> { sites.iter().copied().collect() }

#[test]
fn with_no_town_picked_every_leg_is_drawn() {
    let shown = shown_legs(&two_routes(), None);
    assert_eq!(shown, None);
    assert!(is_shown(&shown, (1, 1)));
    assert!(leg_towns(&two_routes(), &shown).is_empty());
}

#[test]
fn a_picked_town_draws_the_legs_that_leave_from_or_arrive_at_it() {
    // B is dock 1 of the first route: legs 1 (A->B) and 2 (B->C)
    let shown = shown_legs(&two_routes(), Some(&picked(&[2])));
    assert_eq!(shown, Some([(0, 1), (0, 2)].into_iter().collect()));
    assert_eq!(leg_towns(&two_routes(), &shown), picked(&[1, 2, 3]));
}

#[test]
fn picked_towns_add_up_across_routes() {
    // C is on both routes; D only on the second
    let shown = shown_legs(&two_routes(), Some(&picked(&[3, 4])));
    assert_eq!(
        shown,
        Some([(0, 0), (0, 2), (1, 0), (1, 1)].into_iter().collect())
    );
    assert_eq!(leg_towns(&two_routes(), &shown), picked(&[1, 2, 3, 4]));
}

#[test]
fn an_airship_is_drawn_only_on_a_leg_drawn() {
    let map = triangle(vec![]);
    let shown: Shown = Some([(0, 1)].into_iter().collect());
    assert!(ship_shown(&ship(1, 0, 1, false), &map, &shown));
    assert!(!ship_shown(&ship(2, 0, 2, false), &map, &shown));
    // Docked at dock 0, it leaves by leg 1
    assert!(ship_shown(&ship(3, 0, 0, true), &map, &shown));
    assert!(ship_shown(&ship(4, 0, 2, false), &map, &None));
}

#[test]
fn only_the_legs_drawn_become_pieces() {
    let map = triangle(vec![]);
    let shown: Shown = Some([(0, 1)].into_iter().collect());
    let pieces = route_pieces(&map, |p| p, HALF, &[(0, 1)], &shown);
    assert_eq!(solid_ends(&pieces), vec![(v(0.0, 0.0), v(50.0, 0.0))]);
    assert!(pieces.iter().all(|p| p.solid));
}

#[test]
fn the_dock_towns_are_listed_by_name_each_once() {
    let town = |site: SiteId, x: f32, name: &str| {
        Marker::at(v(x, 0.0))
            .with_kind(MarkerKind::Town)
            .with_label(Content::Plain(name.into()))
            .with_site_id(site)
    };
    let markers = [
        town(3, 0.0, "Cove"),
        town(1, 1.0, "Ashby"),
        town(9, 2.0, "No dock"),
    ];
    let name = |m: &Marker| match &m.label {
        Some(Content::Plain(s)) => s.clone(),
        _ => String::new(),
    };
    let places = dock_places(&two_routes(), markers.iter(), name);
    let listed = places
        .iter()
        .map(|p| (p.site, p.name.as_str(), p.dock))
        .collect::<Vec<_>>();
    assert_eq!(listed, vec![(1, "Ashby", true), (3, "Cove", true)]);
}
