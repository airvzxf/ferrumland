use super::*;
use crate::{
    Land,
    site::{Plot, PlotKind, plot::Castle},
};
use common::map::MarkerKind;
use rand::{SeedableRng, rngs::SmallRng};
use vek::Aabr;

fn town() -> Site {
    let mut site = Site::default();
    site.origin = Vec2::new(4096, 8192);
    site
}

fn add_castle(site: &mut Site, min: Vec2<i32>) {
    let aabr = Aabr { min, max: min + 16 };
    let gate = Aabr {
        min: Vec2::new(min.x + 5, min.y),
        max: Vec2::new(min.x + 8, min.y + 1),
    };
    let castle = Castle::generate(
        &Land::empty(),
        &mut SmallRng::seed_from_u64(0),
        site,
        aabr,
        gate,
    );
    site.create_plot(Plot {
        kind: PlotKind::Castle(castle),
        root_tile: aabr.center(),
        tiles: Default::default(),
    });
}

#[test]
fn town_without_castle_has_no_castle_marker() {
    assert!(town_castles(&town()).is_empty());
}

#[test]
fn castle_marker_sits_at_the_centre_of_the_castle_plot() {
    let mut site = town();
    add_castle(&mut site, Vec2::new(10, -20));
    assert_eq!(town_castles(&site), [
        site.tile_center_wpos(Vec2::new(18, -12))
    ]);
}

#[test]
fn every_castle_of_a_town_gets_a_marker() {
    let mut site = town();
    add_castle(&mut site, Vec2::new(10, 10));
    add_castle(&mut site, Vec2::new(-40, 10));
    assert_eq!(town_castles(&site).len(), 2);
}

#[test]
fn castle_marker_is_a_castle_named_after_its_town() {
    let m = marker(Vec2::new(100, 200), Some("Bosque Alto"));
    // Built twice, it is the same marker (no random seed in map data).
    assert_eq!(m, marker(Vec2::new(100, 200), Some("Bosque Alto")));
    assert_eq!(m.kind, MarkerKind::Castle);
    assert_eq!(m.wpos, Vec2::new(100.0, 200.0));
    assert_eq!(
        m.label,
        Some(common::comp::Content::Localized {
            key: "hud-map-town_castle".to_string(),
            seed: 0,
            args: [(
                "town".to_string(),
                common::comp::Content::Plain("Bosque Alto".to_string()).into()
            )]
            .into_iter()
            .collect(),
        })
    );
    assert_eq!(m.site, None);
}

#[test]
fn castle_of_a_nameless_town_keeps_the_default_title() {
    assert_eq!(marker(Vec2::new(1, 2), None).label, None);
}
