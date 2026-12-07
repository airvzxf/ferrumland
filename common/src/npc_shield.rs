//! Villagers, guards and adventurers can't be hurt by players.
//!
//! Attacks from a player, or from a player's pet, do nothing to an entity
//! with [`Alignment::Npc`]: no damage, no effects, so the NPC never gets
//! angry either. Bandits, cultists, pirates, monsters, wild and farm
//! animals can still be hurt. Not even a force-PvP aura lifts the shield.

use crate::comp::Alignment;

#[cfg(test)] mod tests;

/// Returns true when an attack must do nothing: the attacker is a player (or
/// a player's pet) and the target is a village NPC.
pub fn protects(attacker_is_player: bool, target: Option<&Alignment>) -> bool {
    attacker_is_player && matches!(target, Some(Alignment::Npc))
}
