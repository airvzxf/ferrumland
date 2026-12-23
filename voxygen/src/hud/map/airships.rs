//! Airship routes and airships on the world map (ferrumland #5, #6): which
//! pieces of each route to draw, in which colour, and what the label under
//! each airship says. The map filters can pick dock towns: then only the
//! legs from or to those towns are drawn, with their airships.

use super::filters::{self, Place, SiteId};
use common::{
    map::{Marker, MarkerKind},
    map_airships::{AirshipMap, AirshipPos},
};
use std::collections::HashSet;
use vek::*;

/// Length of a dash and of the gap after it, in pixels.
pub const DASH: f32 = 6.0;
pub const GAP: f32 = 5.0;

/// One colour per route, repeated when there are more routes.
pub const ROUTE_COLORS: [[f32; 3]; 8] = [
    [0.95, 0.75, 0.25],
    [0.35, 0.75, 0.95],
    [0.90, 0.40, 0.40],
    [0.45, 0.85, 0.45],
    [0.80, 0.50, 0.90],
    [0.95, 0.55, 0.20],
    [0.30, 0.85, 0.75],
    [0.90, 0.90, 0.90],
];

pub fn route_color(route: usize) -> [f32; 3] { ROUTE_COLORS[route % ROUTE_COLORS.len()] }

/// What the label under an airship says.
#[derive(Debug, PartialEq, Eq)]
pub enum Label {
    /// Docked, departure time unknown.
    Docked,
    /// Docked: minutes and seconds until it leaves.
    Departs { minutes: u32, seconds: u32 },
    /// Minutes until it docks, at least 1.
    Minutes(u32),
}

pub fn label(docked: bool, eta_secs: Option<u32>, depart_secs: Option<u32>) -> Option<Label> {
    if docked {
        Some(depart_secs.map_or(Label::Docked, |secs| Label::Departs {
            minutes: secs / 60,
            seconds: secs % 60,
        }))
    } else {
        eta_secs.map(|secs| Label::Minutes(secs.div_ceil(60).max(1)))
    }
}

/// The part of `a`-`b` inside the rectangle of half size `half` centred on
/// the origin, as the fractions of the segment where it enters and leaves.
fn clip(a: Vec2<f32>, b: Vec2<f32>, half: Vec2<f32>) -> Option<(f32, f32)> {
    let d = b - a;
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for (p, q) in [
        (-d.x, a.x + half.x),
        (d.x, half.x - a.x),
        (-d.y, a.y + half.y),
        (d.y, half.y - a.y),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    (t0 < t1).then_some((t0, t1))
}

/// The piece of `a`-`b` inside the map, drawn whole.
pub fn solid(a: Vec2<f32>, b: Vec2<f32>, half: Vec2<f32>) -> Option<(Vec2<f32>, Vec2<f32>)> {
    clip(a, b, half).map(|(t0, t1)| (a + (b - a) * t0, a + (b - a) * t1))
}

/// The dashes of `a`-`b` inside the map. Dashes start at `a`, so they keep
/// their place while the map is dragged.
pub fn dashed(a: Vec2<f32>, b: Vec2<f32>, half: Vec2<f32>) -> Vec<(Vec2<f32>, Vec2<f32>)> {
    let Some((t0, t1)) = clip(a, b, half) else {
        return Vec::new();
    };
    let len = a.distance(b);
    if len <= f32::EPSILON {
        return Vec::new();
    }
    let dir = (b - a) / len;
    let (from, to) = (t0 * len, t1 * len);
    let period = DASH + GAP;
    let mut start = (from / period).floor() * period;
    let mut dashes = Vec::new();
    while start < to {
        let (s, e) = (start.max(from), (start + DASH).min(to));
        if e > s {
            dashes.push((a + dir * s, a + dir * e));
        }
        start += period;
    }
    dashes
}

/// The leg an airship flies or, docked, the one it leaves by: docked at
/// `docks[leg]`, it leaves along leg `leg + 1`, looping at the end.
pub fn heading_leg(ship: &AirshipPos, legs: usize) -> u16 {
    if ship.docked && legs > 0 {
        ((ship.leg as usize + 1) % legs) as u16
    } else {
        ship.leg
    }
}

/// A click on airship `clicked` picks it like a radio button: picked again,
/// it is dropped.
pub fn click(selected: Option<u64>, clicked: u64) -> Option<u64> {
    (selected != Some(clicked)).then_some(clicked)
}

/// The pick is dropped once its airship is no longer sent.
pub fn keep(selected: Option<u64>, map: &AirshipMap) -> Option<u64> {
    selected.filter(|id| map.ships.iter().any(|ship| ship.id == *id))
}

/// The `(route, leg)` drawn solid: the heading leg of the picked airship,
/// then that of the one under the mouse, each once.
pub fn solid_legs(
    map: &AirshipMap,
    selected: Option<u64>,
    hovered: Option<u64>,
) -> Vec<(u16, u16)> {
    let mut legs = Vec::new();
    for id in [selected, hovered].into_iter().flatten() {
        let Some(ship) = map.ships.iter().find(|ship| ship.id == id) else {
            continue;
        };
        let docks = map
            .routes
            .get(ship.route as usize)
            .map_or(0, |route| route.docks.len());
        let leg = (ship.route, heading_leg(ship, docks));
        if !legs.contains(&leg) {
            legs.push(leg);
        }
    }
    legs
}

/// A straight piece of a route to draw, in map pixels.
#[derive(Debug, PartialEq)]
pub struct Piece {
    pub route: usize,
    pub from: Vec2<f32>,
    pub to: Vec2<f32>,
    /// One of the `solid` legs; the rest is dashed.
    pub solid: bool,
}

/// A `(route, leg)`: leg `i` flies from `docks[i - 1]` to `docks[i]`,
/// looping at the start.
pub type Leg = (u16, u16);

/// The legs drawn, or `None` for all of them.
pub type Shown = Option<HashSet<Leg>>;

/// The town site of each dock of each route, as [`dock_town`] names it.
pub fn dock_sites<'a>(
    map: &AirshipMap,
    markers: impl Iterator<Item = &'a Marker> + Clone,
) -> Vec<Vec<Option<SiteId>>> {
    map.routes
        .iter()
        .map(|route| {
            route
                .docks
                .iter()
                .map(|dock| dock_town(*dock, markers.clone()).and_then(|m| m.site))
                .collect()
        })
        .collect()
}

/// The towns with a dock for the filter tree, by name, each once.
pub fn dock_places<'a>(
    sites: &[Vec<Option<SiteId>>],
    markers: impl Iterator<Item = &'a Marker>,
    name: impl Fn(&Marker) -> String,
) -> Vec<Place> {
    let sites = sites.iter().flatten().flatten().collect::<HashSet<_>>();
    let mut places = markers
        .filter_map(|m| m.site.filter(|s| sites.contains(s)).map(|s| (s, m)))
        .map(|(site, m)| filters::dock(site, name(m)))
        .collect::<Vec<_>>();
    places.sort_by(|a, b| a.name.cmp(&b.name).then(a.site.cmp(&b.site)));
    places.dedup_by_key(|p| p.site);
    places
}

/// With towns `picked`, the legs that leave from or arrive at one of them.
pub fn shown_legs(sites: &[Vec<Option<SiteId>>], picked: Option<&HashSet<SiteId>>) -> Shown {
    let picked = picked?;
    let is_picked = |site: &Option<SiteId>| site.is_some_and(|s| picked.contains(&s));
    let mut legs = HashSet::new();
    for (route, docks) in sites.iter().enumerate() {
        let n = docks.len();
        for leg in 0..n {
            if is_picked(&docks[(leg + n - 1) % n]) || is_picked(&docks[leg]) {
                legs.insert((route as u16, leg as u16));
            }
        }
    }
    Some(legs)
}

pub fn is_shown(shown: &Shown, leg: Leg) -> bool {
    shown.as_ref().is_none_or(|legs| legs.contains(&leg))
}

/// The towns at either end of the legs drawn, shown on the map even when
/// the towns filter hides them. Nothing when every leg is drawn.
pub fn leg_towns(sites: &[Vec<Option<SiteId>>], shown: &Shown) -> HashSet<SiteId> {
    let Some(legs) = shown else {
        return HashSet::new();
    };
    legs.iter()
        .filter_map(|&(route, leg)| {
            let docks = sites.get(route as usize)?;
            let n = docks.len();
            let leg = leg as usize;
            Some([docks[(leg + n - 1) % n], docks[leg]])
        })
        .flatten()
        .flatten()
        .collect()
}

/// Whether an airship is drawn: it flies, or leaves by, a leg drawn.
pub fn ship_shown(ship: &AirshipPos, map: &AirshipMap, shown: &Shown) -> bool {
    let docks = map
        .routes
        .get(ship.route as usize)
        .map_or(0, |route| route.docks.len());
    is_shown(shown, (ship.route, heading_leg(ship, docks)))
}

/// Every piece of the routes drawn (see [`shown_legs`]) inside the map.
/// `to_rpos` turns a world position into map pixels from the centre of the
/// map. Every leg has an airship on a real world, so only the `solid` legs
/// (see [`solid_legs`]) are drawn whole.
pub fn route_pieces(
    map: &AirshipMap,
    to_rpos: impl Fn(Vec2<f32>) -> Vec2<f32>,
    half: Vec2<f32>,
    solid: &[(u16, u16)],
    shown: &Shown,
) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for (route, docks) in map.routes.iter().enumerate().map(|(i, r)| (i, &r.docks)) {
        let n = docks.len();
        for leg in 0..n {
            if !is_shown(shown, (route as u16, leg as u16)) {
                continue;
            }
            let (a, b) = (to_rpos(docks[(leg + n - 1) % n]), to_rpos(docks[leg]));
            let solid = solid.contains(&(route as u16, leg as u16));
            let piece = |(from, to)| Piece {
                route,
                from,
                to,
                solid,
            };
            if solid {
                pieces.extend(self::solid(a, b, half).map(piece));
            } else {
                pieces.extend(dashed(a, b, half).into_iter().map(piece));
            }
        }
    }
    pieces
}

/// Docks have no name: name them after the closest town, if one is near.
pub fn dock_town<'a>(
    dock: Vec2<f32>,
    markers: impl Iterator<Item = &'a Marker>,
) -> Option<&'a Marker> {
    const MAX_DIST: f32 = 400.0;
    markers
        .filter(|m| m.kind == MarkerKind::Town && m.label.is_some())
        .map(|m| (m.wpos.distance_squared(dock), m))
        .filter(|(d, _)| *d <= MAX_DIST * MAX_DIST)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, m)| m)
}

#[cfg(test)] mod tests;
