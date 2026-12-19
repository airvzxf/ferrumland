//! The `/unstuck` command: a way out for players trapped in caves, under the
//! terrain or inside buildings and trees.
//!
//! It moves the character to the nearest safe spot open to the sky (solid
//! ground, no water, lava or tree tops). When there is none within
//! [`SEARCH_RADIUS`] blocks, it moves the character to its last campfire.
//! A character that already stands on the surface stays where it is, so the
//! command never works as a free trip. It cannot be used while dead or in
//! combat, and once used it cools down for [`COOLDOWN_SECS`]. Cooldowns are
//! kept in memory: a server restart clears them.

use crate::{Server, state_ext::StateExt};
use common::{
    character::CharacterId,
    cmd::ServerChatCommand,
    comp::{self, ChatType, Content},
    resources::Time,
    terrain::{Block, BlockKind, TerrainGrid},
    vol::ReadVol,
};
use common_net::msg::ServerGeneral;
use hashbrown::HashMap;
use specs::{Entity as EcsEntity, Join, LendJoin, WorldExt};
use std::ops::Range;
use vek::{Vec2, Vec3};

#[cfg(test)] mod tests;

/// Seconds between two uses of the command by the same character.
pub const COOLDOWN_SECS: f64 = 15.0 * 60.0;
/// Any damage taken within this many seconds means combat.
pub const COMBAT_DAMAGE_SECS: f64 = 15.0;
/// A hostile creature targeting the player within this many blocks means
/// combat.
pub const CHASE_RANGE: f32 = 50.0;
/// How far (in blocks, horizontally) the surface search looks.
pub const SEARCH_RADIUS: i32 = 32;
/// A destination closer than this (in blocks) means the character already
/// stands on the surface.
pub const ON_SURFACE_DIST: f32 = 2.0;

/// The blocks the surface search can see.
pub trait Columns {
    /// The heights that can hold blocks at `xy`, or `None` when that part of
    /// the world is not loaded.
    fn z_range(&self, xy: Vec2<i32>) -> Option<Range<i32>>;
    /// The block at `pos`, or `None` outside the loaded world.
    fn block(&self, pos: Vec3<i32>) -> Option<Block>;
}

impl Columns for TerrainGrid {
    fn z_range(&self, xy: Vec2<i32>) -> Option<Range<i32>> {
        self.get_key(TerrainGrid::chunk_key(xy))
            .map(|chunk| chunk.get_min_z()..chunk.get_max_z())
    }

    fn block(&self, pos: Vec3<i32>) -> Option<Block> { self.get(pos).ok().copied() }
}

/// The spot to stand on at the top of the column `xy`, if it is safe: the
/// highest solid block must be a full block that is not leaves, with no
/// water or lava on it.
pub fn column_surface(world: &impl Columns, xy: Vec2<i32>) -> Option<Vec3<i32>> {
    let range = world.z_range(xy)?;
    for z in range.rev() {
        let block = world.block(xy.with_z(z))?;
        // Lava is not solid: a character sinks into it like into water.
        if block.is_liquid() || block.kind() == BlockKind::Lava {
            return None;
        }
        if block.is_solid() {
            let safe = block.is_filled()
                && !matches!(block.kind(), BlockKind::Leaves | BlockKind::ArtLeaves);
            return safe.then_some(xy.with_z(z + 1));
        }
    }
    None
}

/// The safe surface spot nearest to `from` (straight-line distance) among
/// the columns within [`SEARCH_RADIUS`] blocks, if any.
pub fn nearest_surface(world: &impl Columns, from: Vec3<f32>) -> Option<Vec3<i32>> {
    let center = from.xy().map(|e| e.floor() as i32);
    let mut best: Option<(f32, Vec3<i32>)> = None;
    for dx in -SEARCH_RADIUS..=SEARCH_RADIUS {
        for dy in -SEARCH_RADIUS..=SEARCH_RADIUS {
            let Some(spot) = column_surface(world, center + Vec2::new(dx, dy)) else {
                continue;
            };
            let dist = standing_pos(spot).distance_squared(from);
            if best.is_none_or(|(best_dist, _)| dist < best_dist) {
                best = Some((dist, spot));
            }
        }
    }
    best.map(|(_, spot)| spot)
}

/// Where a character stands on the block spot `spot`: its horizontal center.
pub fn standing_pos(spot: Vec3<i32>) -> Vec3<f32> { spot.as_::<f32>() + Vec3::new(0.5, 0.5, 0.0) }

/// When the character last took damage: from each entity that hurt it, and
/// from the last health change when it was damage with no entity behind it
/// (falls, drowning, lava).
pub fn damage_times(health: &comp::Health) -> Vec<Time> {
    let last = &health.last_change;
    health
        .recent_damagers()
        .map(|(_, time)| time)
        .chain((last.amount < 0.0).then_some(last.time))
        .collect()
}

/// Returns true when the character at `pos` is in combat: it took any damage
/// within [`COMBAT_DAMAGE_SECS`] (see [`damage_times`]), or a hostile
/// creature that targets it is within [`CHASE_RANGE`].
pub fn in_combat(
    pos: Vec3<f32>,
    now: Time,
    hits: impl IntoIterator<Item = Time>,
    chasers: impl IntoIterator<Item = Vec3<f32>>,
) -> bool {
    hits.into_iter()
        .any(|time| now.0 - time.0 < COMBAT_DAMAGE_SECS)
        || chasers
            .into_iter()
            .any(|chaser| chaser.distance(pos) <= CHASE_RANGE)
}

/// When each character last used the command.
#[derive(Default)]
pub struct UnstuckCooldowns(HashMap<CharacterId, Time>);

impl UnstuckCooldowns {
    /// Seconds the character still has to wait, or `None` when it can use
    /// the command now.
    pub fn remaining(&self, character: CharacterId, now: Time) -> Option<f64> {
        let used = self.0.get(&character)?;
        let left = COOLDOWN_SECS - (now.0 - used.0);
        (left > 0.0).then_some(left)
    }

    /// Starts the cooldown of the character and forgets the ones that ended.
    pub fn start(&mut self, character: CharacterId, now: Time) {
        self.0.retain(|_, used| now.0 - used.0 < COOLDOWN_SECS);
        self.0.insert(character, now);
    }
}

pub fn handle_unstuck(
    server: &mut Server,
    client: EcsEntity,
    target: EcsEntity,
    _args: Vec<String>,
    _action: &ServerChatCommand,
) -> Result<(), Content> {
    let ecs = server.state.ecs();
    let now = *ecs.read_resource::<Time>();
    let character = ecs
        .read_storage::<comp::Presence>()
        .get(target)
        .and_then(|presence| presence.kind.character_id())
        .ok_or_else(|| Content::localized("command-unstuck-no_character"))?;
    if ecs
        .read_storage::<comp::Health>()
        .get(target)
        .is_some_and(|health| health.is_dead)
    {
        return Err(Content::localized("command-unstuck-dead"));
    }
    if let Some(left) = ecs
        .read_resource::<UnstuckCooldowns>()
        .remaining(character, now)
    {
        let left = left.ceil() as u64;
        return Err(Content::localized("command-unstuck-cooldown")
            .with_arg("minutes", left / 60)
            .with_arg("seconds", left % 60));
    }
    let pos = ecs
        .read_storage::<comp::Pos>()
        .get(target)
        .map(|pos| pos.0)
        .ok_or_else(|| Content::localized("command-unstuck-no_character"))?;
    let healths = ecs.read_storage::<comp::Health>();
    let hits = healths.get(target).map(damage_times).unwrap_or_default();
    let chasers = (
        &ecs.read_storage::<comp::Agent>(),
        &ecs.read_storage::<comp::Pos>(),
        healths.maybe(),
    )
        .join()
        .filter(|(agent, _, health)| {
            health.is_none_or(|health| !health.is_dead)
                && agent
                    .target
                    .is_some_and(|aim| aim.target == target && aim.hostile)
        })
        .map(|(_, pos, _)| pos.0)
        .collect::<Vec<_>>();
    drop(healths);
    if in_combat(pos, now, hits, chasers) {
        return Err(Content::localized("command-unstuck-in_combat"));
    }

    let surface = nearest_surface(&*server.state.terrain(), pos).map(standing_pos);
    let (to, notice) = match surface {
        Some(spot) if spot.distance(pos) < ON_SURFACE_DIST => {
            return Err(Content::localized("command-unstuck-on_surface"));
        },
        Some(spot) => (spot, "command-unstuck-surface"),
        None => (
            ecs.read_storage::<comp::Waypoint>()
                .get(target)
                .map(|waypoint| waypoint.get_pos())
                .ok_or_else(|| Content::localized("command-unstuck-nowhere"))?,
            "command-unstuck-campfire",
        ),
    };
    server.state.position_mut_reposition(
        target,
        true,
        |current_pos| current_pos.0 = to,
        true,
        false,
    )?;
    server
        .state
        .ecs()
        .write_resource::<UnstuckCooldowns>()
        .start(character, now);
    server.notify_client(
        client,
        ServerGeneral::server_msg(ChatType::CommandInfo, Content::localized(notice)),
    );
    Ok(())
}
