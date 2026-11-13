//! Map markers for the castles built inside towns (#4).
//!
//! Upstream only marks citadel sites as castles, and citadels are no longer
//! generated, so the map's "Castles" filter never had anything to show. The
//! castles players see are plots inside towns.

use crate::site::{PlotKind, Site};
use common::{
    comp::Content,
    map::{Marker, MarkerKind},
};
use vek::Vec2;

/// World position of the centre of every castle plot in `site`.
pub fn town_castles(site: &Site) -> Vec<Vec2<i32>> {
    site.plots()
        .filter(|plot| matches!(plot.kind(), PlotKind::Castle(_)))
        .map(|plot| site.tile_center_wpos(plot.root_tile()))
        .collect()
}

/// The marker of a castle at `wpos`, labelled with its town when it has a name.
pub fn marker(wpos: Vec2<i32>, town: Option<&str>) -> Marker {
    Marker::at(wpos.as_())
        .with_kind(MarkerKind::Castle)
        .with_label(town.map(|town| {
            Content::Localized {
                key: "hud-map-town_castle".to_string(),
                // A fixed seed: map data must be the same every time it is built.
                seed: 0,
                args: [("town".to_string(), Content::Plain(town.to_string()).into())]
                    .into_iter()
                    .collect(),
            }
        }))
}

#[cfg(test)] mod tests;
