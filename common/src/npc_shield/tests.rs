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
