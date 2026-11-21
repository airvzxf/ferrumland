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

fn item(asset: &str) -> Item { Item::new_from_asset_expect(asset) }

#[test]
fn a_pet_takes_food_like_its_trade_does() {
    assert!(is_food(&item("common.items.food.apple_stick")));
}

#[test]
fn a_potion_or_a_weapon_is_not_pet_food() {
    assert!(!is_food(&item("common.items.consumable.potion_minor")));
    assert!(!is_food(&item("common.items.weapons.sword.starter")));
}

#[test]
fn food_is_counted_per_kind_even_across_stacks() {
    let lines = food_lines([
        ("Apple Stick".to_string(), 2),
        ("Cheese".to_string(), 1),
        ("Apple Stick".to_string(), 1),
    ]);
    assert_eq!(lines, ["3 × Apple Stick", "1 × Cheese"]);
}

#[test]
fn a_pet_without_food_has_no_food_lines() {
    assert!(food_lines(std::iter::empty()).is_empty());
}

#[test]
fn the_food_goes_next_to_the_name() {
    assert_eq!(
        name_with_food("Wolf".into(), &["3 × Apple Stick".into()]),
        "Wolf · 3 × Apple Stick"
    );
    assert_eq!(
        name_with_food("Wolf".into(), &[
            "3 × Apple Stick".into(),
            "1 × Cheese".into()
        ]),
        "Wolf · 3 × Apple Stick, 1 × Cheese"
    );
}

#[test]
fn without_food_the_name_is_unchanged() {
    assert_eq!(name_with_food("Wolf".into(), &[]), "Wolf");
}
