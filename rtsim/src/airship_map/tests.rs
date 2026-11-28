use super::*;
use world::civ::airship_travel::{AirshipDockPlatform, RouteLegSegment};

fn seg(
    phase: AirshipFlightPhase,
    from: (f32, f32),
    to: (f32, f32),
    duration: f32,
) -> RouteLegSegment {
    let (from, to) = (Vec2::from(from), Vec2::from(to));
    RouteLegSegment {
        flight_phase: phase,
        from_world_pos: from,
        to_world_pos: to,
        distance: from.distance(to),
        duration,
        route_time: 0.0,
    }
}

/// A leg from x = 0 to a dock at x = 1000: cruising at 10 blocks/s, then
/// 20 s of transition, 30 s of descent, 60 s docked and 30 s of ascent.
fn leg(dest_index: usize) -> AirshipRouteLeg {
    use AirshipFlightPhase::*;
    AirshipRouteLeg {
        dest_index,
        platform: AirshipDockPlatform::EastPlatform,
        segments: [
            seg(DepartureCruise, (0.0, 0.0), (400.0, 0.0), 40.0),
            seg(ApproachCruise, (400.0, 0.0), (800.0, 0.0), 40.0),
            seg(Transition, (800.0, 0.0), (1000.0, 0.0), 20.0),
            seg(Descent, (1000.0, 0.0), (1000.0, 0.0), 30.0),
            seg(Docked, (1000.0, 0.0), (1000.0, 0.0), 60.0),
            seg(Ascent, (1000.0, 0.0), (1000.0, 0.0), 30.0),
        ],
    }
}

fn route() -> Vec<AirshipRouteLeg> { vec![leg(2), leg(0), leg(1)] }

#[test]
fn a_route_lists_the_dock_of_each_leg_in_order() {
    let centers = [
        Vec2::new(1.0, 1.0),
        Vec2::new(2.0, 2.0),
        Vec2::new(3.0, 3.0),
    ];
    let route = route_docks(&route(), |i| centers[i]);
    assert_eq!(route.docks, vec![centers[2], centers[0], centers[1]]);
}

#[test]
fn halfway_through_the_cruise_the_rest_of_the_leg_is_left() {
    // 20 s to x = 400, 40 s more cruise, 20 s transition, 30 s descent
    let eta = eta_secs(
        &leg(0),
        AirshipFlightPhase::DepartureCruise,
        Vec2::new(200.0, 0.0),
    );
    assert_eq!(eta, Some(110.0));
}

#[test]
fn in_the_descent_only_the_descent_is_left() {
    let eta = eta_secs(&leg(0), AirshipFlightPhase::Descent, Vec2::new(1000.0, 0.0));
    assert_eq!(eta, Some(30.0));
}

#[test]
fn docked_there_is_no_arrival_time() {
    assert_eq!(
        eta_secs(&leg(0), AirshipFlightPhase::Docked, Vec2::new(1000.0, 0.0)),
        None
    );
}

#[test]
fn a_ship_past_its_segment_end_is_not_counted_as_late() {
    // Blown past the end of the transition: never more than the segment
    let eta = eta_secs(
        &leg(0),
        AirshipFlightPhase::Transition,
        Vec2::new(-5000.0, 0.0),
    );
    assert_eq!(eta, Some(50.0));
}

#[test]
fn a_docked_ship_points_at_its_dock() {
    let ship = ship_pos(
        &route(),
        7,
        0,
        1,
        AirshipFlightPhase::Docked,
        Vec2::new(1000.0, 0.0),
        Some(74.6),
    );
    assert_eq!(ship.leg, 1);
    assert!(ship.docked);
    assert_eq!(ship.eta_secs, None);
    assert_eq!(ship.depart_secs, Some(75));
    assert_eq!(ship.ramp, DockRamp::East);
}

#[test]
fn only_a_docked_ship_counts_down_to_its_departure() {
    let docked = |left| {
        ship_pos(
            &route(),
            7,
            0,
            1,
            AirshipFlightPhase::Docked,
            Vec2::zero(),
            left,
        )
        .depart_secs
    };
    assert_eq!(docked(None), None);
    assert_eq!(docked(Some(-2.0)), Some(0));
    let cruising = ship_pos(
        &route(),
        7,
        0,
        1,
        AirshipFlightPhase::ApproachCruise,
        Vec2::new(600.0, 0.0),
        Some(30.0),
    );
    assert_eq!(cruising.depart_secs, None);
}

#[test]
fn a_ship_leaving_the_dock_already_heads_to_the_next_one() {
    let ship = ship_pos(
        &route(),
        7,
        0,
        2,
        AirshipFlightPhase::Ascent,
        Vec2::new(1000.0, 0.0),
        None,
    );
    // The last leg wraps to the first one
    assert_eq!(ship.leg, 0);
    assert!(!ship.docked);
    // 30 s ascent + the whole next leg up to its descent (40+40+20+30)
    assert_eq!(ship.eta_secs, Some(160));
}

#[test]
fn a_climbing_ship_counts_only_the_climb_left() {
    let ship = ship_pos(
        &route(),
        7,
        0,
        2,
        AirshipFlightPhase::Ascent,
        Vec2::new(1000.0, 0.0),
        Some(10.0),
    );
    // 10 s of climb left + the whole next leg up to its descent (130)
    assert_eq!(ship.eta_secs, Some(140));
}

#[test]
fn a_cruising_ship_keeps_its_leg() {
    let ship = ship_pos(
        &route(),
        7,
        3,
        1,
        AirshipFlightPhase::ApproachCruise,
        Vec2::new(600.0, 0.0),
        None,
    );
    assert_eq!((ship.route, ship.leg, ship.docked), (3, 1, false));
    assert_eq!(ship.eta_secs, Some(70));
}

#[test]
fn each_ship_keeps_the_id_of_its_captain_on_every_leg() {
    let ids = [
        AirshipFlightPhase::DepartureCruise,
        AirshipFlightPhase::Docked,
        AirshipFlightPhase::Ascent,
    ]
    .map(|phase| ship_pos(&route(), 42, 0, 1, phase, Vec2::zero(), None).id);
    assert_eq!(ids, [42, 42, 42]);
}
