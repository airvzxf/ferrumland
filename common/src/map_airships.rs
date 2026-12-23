//! Airships and their routes for the world map (ferrumland #5, #6).

use serde::{Deserialize, Serialize};
use vek::*;

/// Every airship route and where each airship is, sent whole every few
/// seconds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AirshipMap {
    pub routes: Vec<AirshipRoute>,
    pub ships: Vec<AirshipPos>,
}

/// A route is a loop: leg `i` flies from `docks[i - 1]` to `docks[i]`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AirshipRoute {
    pub docks: Vec<Vec2<f32>>,
}

/// Which ramp of the airship dock the airship uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockRamp {
    North,
    East,
    South,
    West,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AirshipPos {
    /// Stable while the airship flies: its captain's id.
    pub id: u64,
    /// Index in [`AirshipMap::routes`].
    pub route: u16,
    /// The leg it flies, or the leg whose dock it is docked at.
    pub leg: u16,
    pub wpos: Vec2<f32>,
    /// Docked at `docks[leg]`.
    pub docked: bool,
    /// Whole seconds until it docks at `docks[leg]`; `None` while docked.
    pub eta_secs: Option<u32>,
    /// Whole seconds until it leaves the dock; `None` unless docked.
    pub depart_secs: Option<u32>,
    /// The ramp it docks at (or is docked at).
    pub ramp: DockRamp,
}
