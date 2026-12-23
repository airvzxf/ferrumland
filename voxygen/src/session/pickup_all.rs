//! One press of the interact key on an item picks up that item and every
//! other item within reach that belongs to you or to your group, nearest
//! first (ferrumland #112). The server still checks reach and ownership of each
//! item.

use client::Client;
use common::{
    comp::{self, loot_owner::LootOwnerKind},
    consts::MAX_PICKUP_RANGE,
    uid::Uid,
};
use specs::{Entity as EcsEntity, Join, WorldExt};

#[cfg(test)] mod tests;

/// The most items one press picks up, the targeted one included.
pub const MAX_ITEMS: usize = 20;

/// Returns true when loot owned by `owner` belongs to the player `me`, who is
/// in `group`.
pub fn is_mine(owner: LootOwnerKind, me: Uid, group: Option<comp::Group>) -> bool {
    match owner {
        LootOwnerKind::Player(uid) => uid == me,
        LootOwnerKind::Group(owner) => group == Some(owner),
    }
}

/// The items to pick up: `first`, then the `(item, distance, mine)` items
/// that are mine and within reach, nearest first, [`MAX_ITEMS`] at most.
pub fn choose<E: Copy + PartialEq>(
    first: E,
    nearby: impl IntoIterator<Item = (E, f32, bool)>,
) -> Vec<E> {
    let mut others = nearby
        .into_iter()
        .filter(|(item, dist, mine)| *mine && *item != first && *dist <= MAX_PICKUP_RANGE)
        .map(|(item, dist, _)| (item, dist))
        .collect::<Vec<_>>();
    others.sort_by(|a, b| a.1.total_cmp(&b.1));
    std::iter::once(first)
        .chain(others.into_iter().map(|(item, _)| item))
        .take(MAX_ITEMS)
        .collect()
}

/// The items one press on `first` picks up, read from the client's world.
pub fn targets(client: &Client, first: EcsEntity) -> Vec<EcsEntity> {
    let ecs = client.state().ecs();
    let player = client.entity();
    let positions = ecs.read_storage::<comp::Pos>();
    let (Some(me), Some(here)) = (
        ecs.read_storage::<Uid>().get(player).copied(),
        positions.get(player).map(|pos| pos.0),
    ) else {
        return vec![first];
    };
    let group = ecs.read_storage::<comp::Group>().get(player).copied();
    let nearby = (
        &ecs.entities(),
        &positions,
        &ecs.read_storage::<comp::LootOwner>(),
    )
        .join()
        .map(|(item, pos, owner)| {
            (
                item,
                pos.0.distance(here),
                is_mine(owner.owner(), me, group),
            )
        })
        .collect::<Vec<_>>();
    choose(first, nearby)
}
