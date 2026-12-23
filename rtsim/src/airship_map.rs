//! Airship routes and positions for the world map, and the time each airship
//! needs to reach its next dock (ferrumland #5, #6).

use common::map_airships::{AirshipPos, AirshipRoute, DockRamp};
use vek::*;
use world::civ::airship_travel::{AirshipDockPlatform, AirshipFlightPhase, AirshipRouteLeg};

/// The leg segments flown before docking: cruises, transition and descent.
const DESCENT: usize = AirshipFlightPhase::Descent as usize;

/// The docks of a route in flying order: the destination of each leg.
pub fn route_docks(
    legs: &[AirshipRouteLeg],
    dock_center: impl Fn(usize) -> Vec2<f32>,
) -> AirshipRoute {
    AirshipRoute {
        docks: legs.iter().map(|leg| dock_center(leg.dest_index)).collect(),
    }
}

/// Seconds until the airship flying `leg` in `phase` at `pos` docks, or
/// `None` once docked or climbing away.
pub fn eta_secs(leg: &AirshipRouteLeg, phase: AirshipFlightPhase, pos: Vec2<f32>) -> Option<f32> {
    let current = phase as usize;
    if current > DESCENT {
        return None;
    }
    let segment = &leg.segments[current];
    // Segments without horizontal travel (the descent) count whole
    let left = if segment.distance >= 1.0 {
        let speed = segment.distance / segment.duration.max(f32::EPSILON);
        (pos.distance(segment.to_world_pos) / speed).min(segment.duration)
    } else {
        segment.duration
    };
    Some(
        left + leg.segments[current + 1..=DESCENT]
            .iter()
            .map(|s| s.duration)
            .sum::<f32>(),
    )
}

/// Where the airship `id` of route `route_index` is for the map. While it
/// climbs away from a dock it already heads to the next one. `phase_left` is
/// the time left in `phase`, when the pilot knows it.
pub fn ship_pos(
    legs: &[AirshipRouteLeg],
    id: u64,
    route_index: usize,
    leg_index: usize,
    phase: AirshipFlightPhase,
    pos: Vec2<f32>,
    phase_left: Option<f32>,
) -> AirshipPos {
    let (leg, eta) = match phase {
        AirshipFlightPhase::Docked => (leg_index, None),
        AirshipFlightPhase::Ascent => {
            let next = (leg_index + 1) % legs.len().max(1);
            let climb = phase_left.unwrap_or_else(|| {
                legs.get(leg_index)
                    .map_or(0.0, |leg| leg.segments[phase as usize].duration)
            });
            let flight = legs.get(next).map(|leg| {
                leg.segments[..=DESCENT]
                    .iter()
                    .map(|s| s.duration)
                    .sum::<f32>()
            });
            (next, flight.map(|f| climb + f))
        },
        _ => (
            leg_index,
            legs.get(leg_index)
                .and_then(|leg| eta_secs(leg, phase, pos)),
        ),
    };
    AirshipPos {
        id,
        route: route_index as u16,
        leg: leg as u16,
        wpos: pos,
        docked: phase == AirshipFlightPhase::Docked,
        eta_secs: eta.map(|secs| secs.round() as u32),
        depart_secs: phase_left
            .filter(|_| phase == AirshipFlightPhase::Docked)
            .map(|secs| secs.max(0.0).round() as u32),
        ramp: legs
            .get(leg)
            .map_or(DockRamp::North, |leg| ramp(leg.platform)),
    }
}

fn ramp(platform: AirshipDockPlatform) -> DockRamp {
    match platform {
        AirshipDockPlatform::NorthPlatform => DockRamp::North,
        AirshipDockPlatform::EastPlatform => DockRamp::East,
        AirshipDockPlatform::SouthPlatform => DockRamp::South,
        AirshipDockPlatform::WestPlatform => DockRamp::West,
    }
}

#[cfg(test)] mod tests;
