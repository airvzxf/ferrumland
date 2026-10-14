use super::*;

#[test]
fn clicking_a_recipe_selects_it() {
    assert_eq!(after_click(None, "bread"), "bread");
}

#[test]
fn clicking_the_selected_recipe_keeps_it_selected() {
    assert_eq!(after_click(Some("bread"), "bread"), "bread");
}

#[test]
fn clicking_another_recipe_moves_the_selection() {
    assert_eq!(after_click(Some("bread"), "soup"), "soup");
}

#[test]
fn switching_tab_selects_the_first_recipe() {
    assert_eq!(
        keep_or_first(Some("soup"), true, Some("bread")),
        Some("bread".to_string())
    );
}

#[test]
fn the_selection_stays_while_nothing_resets_it() {
    assert_eq!(
        keep_or_first(Some("soup"), false, Some("bread")),
        Some("soup".to_string())
    );
}

#[test]
fn with_nothing_selected_the_first_recipe_is_selected() {
    assert_eq!(
        keep_or_first(None, false, Some("bread")),
        Some("bread".to_string())
    );
}

#[test]
fn an_empty_tab_selects_nothing() {
    assert_eq!(keep_or_first(Some("soup"), true, None), None);
    assert_eq!(keep_or_first(None, false, None), None);
}
