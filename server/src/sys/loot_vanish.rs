//! Loot from a kill that nobody picks up vanishes when its ownership ends,
//! instead of becoming free for anyone (NPCs included) to take.
//!
//! The deadline holds even when the owner dies, leaves the game or the
//! owning group breaks up: the loot stays owned until then and vanishes.
//! Items a player drops, mines or harvests keep the old rule and become
//! free when their ownership ends.

#[cfg(test)] mod tests;

/// What happens to an owned item on this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// It stays owned.
    Keep,
    /// Its ownership ends: anyone may pick it up.
    Free,
    /// It is deleted from the world.
    Vanish,
}

/// The fate of an owned item: `vanishes` marks loot from a kill, `expired`
/// says its ownership time ran out, and `owner_gone` that the owning player
/// or group no longer exists.
pub fn fate(vanishes: bool, expired: bool, owner_gone: bool) -> Fate {
    match (vanishes, expired, owner_gone) {
        (true, true, _) => Fate::Vanish,
        (true, false, _) => Fate::Keep,
        (false, true, _) | (false, _, true) => Fate::Free,
        (false, false, false) => Fate::Keep,
    }
}
