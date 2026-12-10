//! Players and village NPCs (villagers, guards and adventurers) don't hurt
//! each other by accident.
//!
//! Attacks from a player, or from a player's pet, do nothing to an entity
//! with [`Alignment::Npc`]: no damage, no effects, so the NPC never gets
//! angry either. Bandits, cultists, pirates, monsters, wild and farm
//! animals can still be hurt. Not even a force-PvP aura lifts the shield,
//! and attacks that hit everyone, such as bombs, respect it too.
//!
//! The other way round, a village NPC's attack only hurts a player, or a
//! player's pet, when the NPC is chasing them (for example after a theft).
//! A guard swinging at a wolf next to a player no longer hits the player.

use crate::{
    comp::{Agent, Alignment, Player},
    uid::IdMaps,
};
use specs::{Entity as EcsEntity, ReadStorage};

#[cfg(test)] mod tests;

/// Returns true when an attack must do nothing: the attacker is a player (or
/// a player's pet) and the target is a village NPC.
pub fn protects(attacker_is_player: bool, target: Option<&Alignment>) -> bool {
    attacker_is_player && matches!(target, Some(Alignment::Npc))
}

/// Returns true when a village NPC (or its pet) must not hurt a player (or a
/// player's pet), because the NPC isn't chasing them.
pub fn spares_player(
    attacker: Option<&Alignment>,
    target_is_player: bool,
    chasing_target: bool,
) -> bool {
    matches!(attacker, Some(Alignment::Npc)) && target_is_player && !chasing_target
}

/// Returns true when `attacker` must not harm `target` under either rule of
/// this module. Pets count as their owners.
pub fn blocks(
    alignments: &ReadStorage<Alignment>,
    players: &ReadStorage<Player>,
    agents: &ReadStorage<Agent>,
    id_maps: &IdMaps,
    attacker: EcsEntity,
    target: EcsEntity,
) -> bool {
    let owner_if_pet = |entity| match alignments.get(entity) {
        Some(Alignment::Owned(uid)) => id_maps.uid_entity(*uid).unwrap_or(entity),
        _ => entity,
    };
    let attacker_owner = owner_if_pet(attacker);
    let target_owner = owner_if_pet(target);
    let chasing_target = agents
        .get(attacker)
        .and_then(|agent| agent.target)
        .is_some_and(|chased| chased.hostile && owner_if_pet(chased.target) == target_owner);

    protects(players.contains(attacker_owner), alignments.get(target))
        || spares_player(
            alignments.get(attacker_owner),
            players.contains(target_owner),
            chasing_target,
        )
}
