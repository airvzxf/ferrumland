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
