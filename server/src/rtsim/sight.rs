//! Whether an NPC can see a player, for thefts and the wanted status (#31).

use common::{
    comp::{Body, Pos, Scale},
    terrain::{Block, TerrainGrid},
    vol::ReadVol,
};
use vek::Vec3;

/// How close an NPC must be to witness a theft or keep a player wanted.
pub const SIGHT_RANGE: f32 = 24.0;

/// The position of the eyes of a body standing at `pos`.
pub fn eye_pos(pos: &Pos, body: Option<&Body>, scale: Option<&Scale>) -> Vec3<f32> {
    let eye_height = body.map_or(0.0, |body| body.eye_height(scale.map_or(1.0, |s| s.0)));
    pos.0.with_z(pos.0.z + eye_height)
}

/// Whether `to` is within [`SIGHT_RANGE`] of `from` and no opaque block stands
/// between them.
pub fn can_see(terrain: &TerrainGrid, from: Vec3<f32>, to: Vec3<f32>) -> bool {
    let dist_sqrd = from.distance_squared(to);
    dist_sqrd <= SIGHT_RANGE.powi(2)
        && terrain
            .ray(from, to)
            .until(Block::is_opaque)
            .cast()
            .0
            .powi(2)
            >= dist_sqrd - 0.01
}
