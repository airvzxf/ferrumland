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
