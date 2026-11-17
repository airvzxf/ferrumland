//! Who can offer a quest to a player (#9).
//!
//! The map marks the NPCs near the player that would offer a quest if the
//! player asked. Which quest is drawn only when the player talks to them
//! (`rule::npc_ai::quest::quest_request`), so this rule only checks what every
//! quest needs: an NPC with no job that can pay the cheapest deposit.

use crate::data::actor::Job;
use common::{
    comp::Content,
    map::{Marker, MarkerFlags},
    rtsim::{ActorId, Profession, Role},
};
use vek::Vec2;

/// Coins held in deposit by the cheapest quest (`CourierQuest::Message`).
pub const MIN_QUEST_DEPOSIT: u64 = 150;

/// How far from the player, in blocks, quest givers are marked.
pub const RANGE: f32 = 2000.0;

/// Whether an NPC with this `job`, `role` and `coins` offers quests.
pub fn offers_quests(job: Option<&Job>, role: &Role, coins: u64) -> bool {
    let peaceful = match role {
        Role::Civilised(profession) => !matches!(
            profession,
            Some(Profession::Cultist | Profession::Pirate(_))
        ),
        Role::Wild | Role::Monster | Role::Vehicle => false,
    };
    job.is_none() && peaceful && coins >= MIN_QUEST_DEPOSIT
}

/// Whether an NPC at `npc` is close enough to the player at `player`.
pub fn in_range(player: Vec2<f32>, npc: Vec2<f32>) -> bool {
    player.distance_squared(npc) <= RANGE * RANGE
}

/// The map marker of the quest giver `actor`, at `wpos` and labelled `name`.
pub fn marker(actor: ActorId, wpos: Vec2<f32>, name: Content) -> Marker {
    let mut marker = Marker::at(wpos)
        .with_id(("quest_giver", actor))
        .with_label(name);
    marker.flags.insert(MarkerFlags::IS_QUEST_GIVER);
    marker
}

#[cfg(test)] mod tests;
