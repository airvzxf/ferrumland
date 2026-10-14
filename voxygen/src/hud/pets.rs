//! Rules about the player's own pets.

use common::{comp::Alignment, uid::Uid};

/// Whether the entity with `alignment` is a pet owned by the player `me`.
pub fn is_my_pet(alignment: Option<&Alignment>, me: Option<Uid>) -> bool {
    matches!((alignment, me), (Some(Alignment::Owned(owner)), Some(me)) if *owner == me)
}

/// Whether accepting a trade that gives away items for nothing must ask first.
/// Feeding your own pet is never a loss, so it doesn't ask (#37).
pub fn confirm_gift(partner_is_my_pet: bool) -> bool { !partner_is_my_pet }

#[cfg(test)] mod tests;
