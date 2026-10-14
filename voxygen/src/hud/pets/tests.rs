use super::*;
use std::num::NonZeroU64;

fn uid(n: u64) -> Uid { Uid(NonZeroU64::new(n).unwrap()) }

#[test]
fn a_pet_owned_by_me_is_my_pet() {
    assert!(is_my_pet(Some(&Alignment::Owned(uid(7))), Some(uid(7))));
}

#[test]
fn a_pet_owned_by_someone_else_is_not_my_pet() {
    assert!(!is_my_pet(Some(&Alignment::Owned(uid(8))), Some(uid(7))));
}

#[test]
fn a_trader_is_not_my_pet() {
    assert!(!is_my_pet(Some(&Alignment::Npc), Some(uid(7))));
}

#[test]
fn without_alignment_or_uid_nothing_is_my_pet() {
    assert!(!is_my_pet(None, Some(uid(7))));
    assert!(!is_my_pet(Some(&Alignment::Owned(uid(7))), None));
}

#[test]
fn feeding_my_pet_does_not_ask_for_confirmation() {
    assert!(!confirm_gift(true));
}

#[test]
fn giving_away_items_to_anyone_else_asks_first() {
    assert!(confirm_gift(false));
}
