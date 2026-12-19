use super::*;
use common::{
    combat::{DamageContributor, DamageSource},
    terrain::SpriteKind,
    uid::Uid,
};
use std::num::NonZeroU64;
use vek::Rgb;

/// Loaded columns, each a stack of blocks from z = 0 up, with air above.
#[derive(Default)]
struct Fake(HashMap<Vec2<i32>, Vec<Block>>);

const AIR_ABOVE: i32 = 4;

impl Columns for Fake {
    fn z_range(&self, xy: Vec2<i32>) -> Option<Range<i32>> {
        self.0
            .get(&xy)
            .map(|column| 0..column.len() as i32 + AIR_ABOVE)
    }

    fn block(&self, pos: Vec3<i32>) -> Option<Block> {
        let column = self.0.get(&pos.xy())?;
        Some(
            usize::try_from(pos.z)
                .ok()
                .and_then(|z| column.get(z).copied())
                .unwrap_or_else(Block::empty),
        )
    }
}

fn block(kind: BlockKind) -> Block { Block::new(kind, Rgb::zero()) }

fn water() -> Block { Block::water(SpriteKind::Empty) }

fn ground(height: usize) -> Vec<Block> { vec![block(BlockKind::Grass); height] }

/// Every column within the search radius holds `column(xy)`.
fn world(column: impl Fn(Vec2<i32>) -> Vec<Block>) -> Fake {
    let mut fake = Fake::default();
    for x in -SEARCH_RADIUS..=SEARCH_RADIUS {
        for y in -SEARCH_RADIUS..=SEARCH_RADIUS {
            let xy = Vec2::new(x, y);
            fake.0.insert(xy, column(xy));
        }
    }
    fake
}

#[test]
fn cave_leads_to_the_surface_above() {
    let fake = world(|xy| {
        let mut column = vec![block(BlockKind::Rock); 50];
        if xy == Vec2::zero() {
            column[10..13].fill(Block::empty());
        }
        column
    });
    let spot = nearest_surface(&fake, Vec3::new(0.5, 0.5, 10.0));
    assert_eq!(spot, Some(Vec3::new(0, 0, 50)));
}

#[test]
fn nearest_surface_is_measured_in_three_dimensions() {
    // A mountain 100 blocks high, and a valley 8 blocks high from x = 10 on.
    let fake = world(|xy| ground(if xy.x >= 10 { 8 } else { 100 }));
    let spot = nearest_surface(&fake, Vec3::new(0.5, 0.5, 5.0));
    assert_eq!(spot, Some(Vec3::new(10, 0, 8)));
}

#[test]
fn water_on_top_is_not_a_surface() {
    let fake = world(|xy| {
        let mut column = ground(10);
        if xy.x < 5 {
            column.extend([water(), water()]);
        }
        column
    });
    let spot = nearest_surface(&fake, Vec3::new(0.5, 0.5, 9.0));
    assert_eq!(spot, Some(Vec3::new(5, 0, 10)));
}

#[test]
fn lava_and_tree_tops_are_not_a_surface() {
    let fake = world(|xy| {
        let mut column = ground(10);
        if xy == Vec2::zero() {
            column.push(block(BlockKind::Lava));
        } else if xy.x == 0 || xy.y == 0 {
            column.extend([block(BlockKind::Leaves), block(BlockKind::ArtLeaves)]);
        }
        column
    });
    let spot = nearest_surface(&fake, Vec3::new(0.5, 0.5, 11.0)).expect("a safe column");
    assert_eq!(spot.z, 10);
    assert!(spot.x != 0 && spot.y != 0, "{spot:?} is lava or a tree top");
    assert_eq!(spot.xy().map(i32::abs), Vec2::new(1, 1));
}

#[test]
fn no_surface_under_open_water() {
    let fake = world(|_| {
        let mut column = ground(10);
        column.extend([water(), water(), water()]);
        column
    });
    assert_eq!(nearest_surface(&fake, Vec3::new(0.5, 0.5, 5.0)), None);
}

#[test]
fn unloaded_columns_are_skipped() {
    let mut fake = Fake::default();
    fake.0.insert(Vec2::new(3, 0), ground(10));
    let spot = nearest_surface(&fake, Vec3::new(0.5, 0.5, 10.0));
    assert_eq!(spot, Some(Vec3::new(3, 0, 10)));
}

#[test]
fn standing_on_the_surface_is_detected() {
    let fake = world(|_| ground(10));
    let pos = Vec3::new(0.5, 0.5, 10.0);
    let spot = nearest_surface(&fake, pos).expect("flat ground");
    assert!(standing_pos(spot).distance(pos) < ON_SURFACE_DIST);
}

const FOE: Uid = Uid(NonZeroU64::MIN);
const NOW: Time = Time(1000.0);
const HERE: Vec3<f32> = Vec3::new(0.0, 0.0, 0.0);

#[test]
fn recent_damage_is_combat() {
    assert!(in_combat(HERE, NOW, [Time(990.0)], []));
}

#[test]
fn old_damage_is_not_combat() {
    assert!(!in_combat(HERE, NOW, [Time(980.0)], []));
}

#[test]
fn close_chaser_is_combat() {
    assert!(in_combat(HERE, NOW, [], [Vec3::new(40.0, 0.0, 0.0)]));
}

#[test]
fn far_chaser_is_not_combat() {
    assert!(!in_combat(HERE, NOW, [], [Vec3::new(60.0, 0.0, 0.0)]));
}

fn hurt(health: &mut comp::Health, by: Option<Uid>, cause: DamageSource, time: f64) {
    health.change_by(comp::HealthChange {
        amount: -10.0,
        by: by.map(DamageContributor::Solo),
        cause: Some(cause),
        time: Time(time),
        precise: false,
        instance: 0,
    });
}

fn fresh_health() -> comp::Health {
    comp::Health::new(comp::Body::Humanoid(comp::humanoid::Body::random()))
}

#[test]
fn fall_damage_is_combat() {
    let mut health = fresh_health();
    hurt(&mut health, None, DamageSource::Falling, 995.0);
    assert!(in_combat(HERE, NOW, damage_times(&health), []));
}

#[test]
fn damage_from_a_creature_is_remembered() {
    let mut health = fresh_health();
    hurt(&mut health, Some(FOE), DamageSource::Other, 995.0);
    health.change_by(comp::HealthChange {
        amount: 5.0,
        by: None,
        cause: None,
        time: Time(996.0),
        precise: false,
        instance: 1,
    });
    assert!(in_combat(HERE, NOW, damage_times(&health), []));
}

#[test]
fn healing_is_not_combat() {
    let mut health = fresh_health();
    health.change_by(comp::HealthChange {
        amount: 5.0,
        by: None,
        cause: None,
        time: Time(999.0),
        precise: false,
        instance: 0,
    });
    assert!(!in_combat(HERE, NOW, damage_times(&health), []));
}

const HERO: CharacterId = CharacterId(7);

#[test]
fn cooldown_counts_down() {
    let mut cooldowns = UnstuckCooldowns::default();
    assert_eq!(cooldowns.remaining(HERO, NOW), None);
    cooldowns.start(HERO, NOW);
    assert_eq!(cooldowns.remaining(HERO, NOW), Some(COOLDOWN_SECS));
    assert_eq!(
        cooldowns.remaining(HERO, Time(NOW.0 + COOLDOWN_SECS - 1.0)),
        Some(1.0)
    );
    assert_eq!(cooldowns.remaining(HERO, Time(NOW.0 + COOLDOWN_SECS)), None);
}

#[test]
fn cooldown_is_per_character() {
    let mut cooldowns = UnstuckCooldowns::default();
    cooldowns.start(HERO, NOW);
    assert_eq!(cooldowns.remaining(CharacterId(8), NOW), None);
}

#[test]
fn ended_cooldowns_are_forgotten() {
    let mut cooldowns = UnstuckCooldowns::default();
    cooldowns.start(HERO, NOW);
    cooldowns.start(CharacterId(8), Time(NOW.0 + COOLDOWN_SECS));
    assert_eq!(cooldowns.0.len(), 1);
}
