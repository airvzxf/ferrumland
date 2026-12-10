use super::*;
use crate::uid::Uid;
use std::num::NonZeroU64;

#[test]
fn players_cannot_hurt_village_npcs() {
    assert!(protects(true, Some(&Alignment::Npc)));
}

#[test]
fn npcs_can_still_hurt_each_other() {
    assert!(!protects(false, Some(&Alignment::Npc)));
}

#[test]
fn players_can_hurt_everyone_else() {
    for target in [
        Alignment::Wild,
        Alignment::Enemy,
        Alignment::Tame,
        Alignment::Owned(Uid(NonZeroU64::MIN)),
        Alignment::Passive,
    ] {
        assert!(!protects(true, Some(&target)), "{target:?}");
    }
    assert!(!protects(true, None));
}

#[test]
fn village_npcs_spare_players_they_are_not_chasing() {
    assert!(spares_player(Some(&Alignment::Npc), true, false));
}

#[test]
fn village_npcs_can_hurt_players_they_chase() {
    assert!(!spares_player(Some(&Alignment::Npc), true, true));
}

#[test]
fn other_attackers_and_targets_are_not_spared() {
    for attacker in [
        Alignment::Wild,
        Alignment::Enemy,
        Alignment::Tame,
        Alignment::Owned(Uid(NonZeroU64::MIN)),
        Alignment::Passive,
    ] {
        assert!(!spares_player(Some(&attacker), true, false), "{attacker:?}");
    }
    assert!(!spares_player(None, true, false));
    assert!(!spares_player(Some(&Alignment::Npc), false, false));
}
