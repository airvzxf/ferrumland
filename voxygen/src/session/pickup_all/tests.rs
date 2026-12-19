use super::*;
use std::num::NonZeroU64;

const ME: Uid = Uid(NonZeroU64::MIN);
const OTHER: Uid = Uid(NonZeroU64::new(2).unwrap());
// Group ids are private: two fixed groups stand for any two groups.
const MINE: comp::Group = comp::group::NPC;
const THEIRS: comp::Group = comp::group::ENEMY;

#[test]
fn my_items_and_my_groups_items_are_mine() {
    assert!(is_mine(LootOwnerKind::Player(ME), ME, None));
    assert!(is_mine(LootOwnerKind::Group(MINE), ME, Some(MINE)));
}

#[test]
fn other_owners_items_are_not_mine() {
    assert!(!is_mine(LootOwnerKind::Player(OTHER), ME, None));
    assert!(!is_mine(LootOwnerKind::Group(THEIRS), ME, Some(MINE)));
    assert!(!is_mine(LootOwnerKind::Group(THEIRS), ME, None));
}

#[test]
fn the_targeted_item_comes_first_then_the_nearest() {
    let nearby = [(1, 0.5, true), (2, 4.0, true), (3, 1.0, true)];
    assert_eq!(choose(1, nearby), vec![1, 3, 2]);
}

#[test]
fn items_of_others_or_out_of_reach_are_left() {
    let nearby = [
        (2, 1.0, false),
        (3, MAX_PICKUP_RANGE + 0.1, true),
        (4, 2.0, true),
    ];
    assert_eq!(choose(1, nearby), vec![1, 4]);
}

#[test]
fn one_press_picks_up_twenty_items_at_most() {
    let nearby = (2..100).map(|item| (item, 1.0, true));
    assert_eq!(choose(1, nearby).len(), MAX_ITEMS);
}
