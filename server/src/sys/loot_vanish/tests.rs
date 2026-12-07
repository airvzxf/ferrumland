use super::*;

#[test]
fn kill_loot_vanishes_when_its_time_runs_out() {
    assert_eq!(fate(true, true, false), Fate::Vanish);
}

#[test]
fn kill_loot_stays_owned_until_then() {
    assert_eq!(fate(true, false, false), Fate::Keep);
}

#[test]
fn kill_loot_of_a_missing_owner_waits_for_the_deadline() {
    assert_eq!(fate(true, false, true), Fate::Keep);
    assert_eq!(fate(true, true, true), Fate::Vanish);
}

#[test]
fn other_items_become_free() {
    assert_eq!(fate(false, true, false), Fate::Free);
    assert_eq!(fate(false, false, true), Fate::Free);
    assert_eq!(fate(false, false, false), Fate::Keep);
}
