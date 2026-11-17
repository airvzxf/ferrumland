//! Map markers for the mage towers (#4).
//!
//! The map's "Castles" filter only had citadels and town castles to show, and
//! upstream no longer generates either. The tower players find in forests and
//! grasslands is the mage tower spot, which never had a marker; the filter now
//! shows those.

use common::{
    comp::Content,
    map::{Marker, MarkerKind},
    spot::Spot,
    terrain::CoordinateConversions,
};
use vek::Vec2;

/// The structure of the mage tower in `world.manifests.spots`.
const MAGE_TOWER: &str = "spots_general.mage_tower";

/// Whether `spot` is a mage tower.
pub fn is_mage_tower(spot: &Spot) -> bool {
    matches!(spot, Spot::RonFile(properties) if properties.base_structures == MAGE_TOWER)
}

/// The marker of the mage tower in the chunk `cpos`.
/// It sits at the centre of the chunk, where the spot's structure is placed.
pub fn marker(cpos: Vec2<i32>) -> Marker {
    Marker::at(cpos.cpos_to_wpos_center().as_())
        .with_kind(MarkerKind::Castle)
        .with_label(Some(Content::Localized {
            key: "hud-map-mage_tower".to_string(),
            // A fixed seed: map data must be the same every time it is built.
            seed: 0,
            args: Default::default(),
        }))
}

#[cfg(test)] mod tests;
