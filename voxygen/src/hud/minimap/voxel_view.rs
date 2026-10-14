//! Which part of the voxel minimap image to draw (issue #1).
//!
//! The image is composed on chunk boundaries, so the player sits up to a chunk
//! away from its centre. Zoomed out, drawing all of it left a gap on the top
//! and right sides. The view is cropped to the largest square around the
//! player that the image always covers.

use common::{terrain::TerrainChunkSize, vol::RectVolSize};
use vek::Vec2;

/// Side of the composed voxel minimap image, in blocks (1 pixel = 1 block).
pub const SIDE: f64 = super::VOXEL_MINIMAP_SIDELENGTH as f64;
/// Half side of the square around the player the image always covers: the
/// image reaches at least half its side minus a chunk in every direction.
pub const RADIUS: f64 = SIDE / 2.0 - TerrainChunkSize::RECT_SIZE.x as f64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoxelView {
    /// Centre of the source rectangle, in image pixels.
    pub src_center: [f64; 2],
    /// Side of the source rectangle, in image pixels.
    pub src_side: f64,
    /// Drawn side as a fraction of the minimap side.
    pub scale: f64,
}

/// `in_chunk` is the player's position inside its chunk (0..32 per axis) and
/// `wanted_side` the number of blocks the minimap shows across.
pub fn voxel_view(in_chunk: Vec2<f64>, wanted_side: f64) -> VoxelView {
    let src_side = wanted_side.min(2.0 * RADIUS);
    VoxelView {
        // Rows are flipped when the image is composed, so north is up.
        src_center: [SIDE / 2.0 + in_chunk.x, SIDE / 2.0 - in_chunk.y],
        src_side,
        scale: src_side / wanted_side,
    }
}

#[cfg(test)] mod tests;
