use super::*;

#[test]
fn plain_words_search_in_the_chosen_mode() {
    assert_eq!(parse("iron ingot", SearchMode::Result), Query {
        mode: SearchMode::Result,
        words: vec!["iron", "ingot"],
        unknown_filter: false,
    });
    assert_eq!(
        parse("iron", SearchMode::Ingredient).mode,
        SearchMode::Ingredient
    );
}

#[test]
fn the_old_input_prefix_still_searches_ingredients() {
    assert_eq!(parse("input:iron ingot", SearchMode::Result), Query {
        mode: SearchMode::Ingredient,
        words: vec!["iron", "ingot"],
        unknown_filter: false,
    });
}

#[test]
fn another_prefix_matches_nothing_as_before() {
    assert!(parse("output:iron", SearchMode::Result).unknown_filter);
}

#[test]
fn empty_text_has_no_words() {
    assert!(parse("", SearchMode::Ingredient).words.is_empty());
    assert!(parse("   ", SearchMode::Result).words.is_empty());
}

#[test]
fn the_toggle_shows_ingredient_while_the_prefix_is_typed() {
    assert_eq!(
        effective_mode("input:iron", SearchMode::Result),
        SearchMode::Ingredient
    );
    assert_eq!(
        effective_mode("iron", SearchMode::Result),
        SearchMode::Result
    );
    assert_eq!(
        effective_mode("iron", SearchMode::Ingredient),
        SearchMode::Ingredient
    );
}

#[test]
fn clicking_the_toggle_flips_the_mode() {
    assert_eq!(
        toggle("iron", SearchMode::Result),
        ("iron".to_string(), SearchMode::Ingredient)
    );
    assert_eq!(
        toggle("iron", SearchMode::Ingredient),
        ("iron".to_string(), SearchMode::Result)
    );
}

#[test]
fn clicking_the_toggle_drops_the_typed_prefix() {
    assert_eq!(
        toggle("input:iron", SearchMode::Result),
        ("iron".to_string(), SearchMode::Result)
    );
}

#[test]
fn dropping_an_item_searches_recipes_that_use_it() {
    assert_eq!(
        dropped("Iron Ingot"),
        ("Iron Ingot".to_string(), SearchMode::Ingredient)
    );
}

#[test]
fn only_an_inventory_item_released_over_the_window_searches() {
    assert!(drop_searches(true, true, true, false));
    // Still dragging
    assert!(!drop_searches(true, false, true, false));
    // Released somewhere else
    assert!(!drop_searches(true, true, false, false));
    // Over an input slot: it fills the slot instead
    assert!(!drop_searches(true, true, true, true));
    // An ability, a hotbar slot, ...
    assert!(!drop_searches(false, true, true, false));
}

#[test]
fn the_mode_toggles_back_and_forth() {
    assert_eq!(SearchMode::Result.toggled(), SearchMode::Ingredient);
    assert_eq!(SearchMode::Ingredient.toggled(), SearchMode::Result);
    assert_eq!(SearchMode::default(), SearchMode::Result);
}

/// A box 10 characters wide.
fn ten(text: &str) -> bool { text.chars().count() <= 10 }

#[test]
fn a_search_that_fits_shows_whole() {
    assert_eq!(visible_from("Iron Ingot", ten), 0);
    assert_eq!(visible_from("", ten), 0);
}

#[test]
fn a_long_search_shows_its_end_as_long_as_it_fits() {
    let text = "Velorite Frag Sword";
    let from = visible_from(text, ten);
    assert_eq!(&text[from..], "Frag Sword");
}

#[test]
fn the_visible_part_starts_on_a_character() {
    let text = "Épée de cristal élégante";
    let from = visible_from(text, ten);
    assert!(text.is_char_boundary(from));
    assert_eq!(text[from..].chars().count(), 10);
}

#[test]
fn typing_in_the_visible_part_keeps_the_hidden_start() {
    let text = "Velorite Frag Sword";
    let from = visible_from(text, ten);
    assert_eq!(edited(text, from, "Frag Swords"), "Velorite Frag Swords");
    assert_eq!(edited(text, from, "Frag Swor"), "Velorite Frag Swor");
}

#[test]
fn the_search_stays_on_one_line() {
    assert_eq!(edited("Iron", 0, "Iron\n"), "Iron");
}
