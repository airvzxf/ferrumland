use super::*;

fn book(id: &str, quality: Quality, known: bool, recipes: &[&str]) -> Book {
    Book {
        id: id.into(),
        title: id.to_uppercase(),
        quality,
        known,
        recipes: recipes
            .iter()
            .map(|k| Recipe {
                key: (*k).into(),
                title: k.to_uppercase(),
            })
            .collect(),
        components: false,
    }
}

fn set(keys: &[&str]) -> HashSet<String> { keys.iter().map(|k| (*k).to_string()).collect() }

#[test]
fn books_go_from_the_most_basic_tier_to_the_top_one() {
    let mut books = vec![
        book("brinestone", Quality::Legendary, false, &[]),
        book("iron", Quality::Common, true, &[]),
        book("cobalt", Quality::High, false, &[]),
        book("cotton", Quality::Common, true, &[]),
    ];
    order(&mut books);
    let ids: Vec<_> = books.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["cotton", "iron", "cobalt", "brinestone"]);
}

#[test]
fn learned_and_missing_books_share_the_same_order() {
    let mut books = vec![
        book("b", Quality::Common, false, &[]),
        book("a", Quality::Common, true, &[]),
    ];
    order(&mut books);
    assert_eq!(books[0].id, "a");
    assert!(!books[1].known);
}

#[test]
fn a_collapsed_book_is_one_line() {
    let books = [book("iron", Quality::Common, true, &[
        "iron_ingot",
        "iron_chest",
    ])];
    assert_eq!(lines(&books, &set(&[])), [Line::Book(0)]);
}

#[test]
fn an_expanded_book_lists_its_recipes_under_it() {
    let books = [
        book("iron", Quality::Common, true, &["iron_ingot", "iron_chest"]),
        book("steel", Quality::Moderate, true, &["steel_ingot"]),
    ];
    assert_eq!(lines(&books, &set(&["iron"])), [
        Line::Book(0),
        Line::Recipe(0, 0),
        Line::Recipe(0, 1),
        Line::Book(1),
    ]);
}

#[test]
fn weapon_components_get_one_line_at_the_end_of_the_book() {
    let mut iron = book("iron", Quality::Common, true, &["iron_ingot"]);
    iron.components = true;
    assert_eq!(lines(&[iron], &set(&["iron"])), [
        Line::Book(0),
        Line::Recipe(0, 0),
        Line::Components(0),
    ]);
}

#[test]
fn paging_counts_two_pages_of_eighteen_lines() {
    assert_eq!(last_spread(0), 0);
    assert_eq!(last_spread(36), 0);
    assert_eq!(last_spread(37), 1);
    assert_eq!(last_spread(73), 2);
}

#[test]
fn the_nineteenth_line_starts_the_right_page() {
    assert_eq!(slot(0), (false, 0));
    assert_eq!(slot(17), (false, 17));
    assert_eq!(slot(18), (true, 0));
    assert_eq!(slot(35), (true, 17));
}

#[test]
fn every_recipe_is_shown_by_default() {
    let iron = book("iron", Quality::Common, true, &["iron_ingot", "iron_chest"]);
    assert!(book_ticked(&iron, &set(&[])));
    assert!(listed_in_crafting("iron_chest", &set(&[])));
}

#[test]
fn unticking_one_recipe_hides_only_that_recipe() {
    let mut hidden = set(&[]);
    apply(&mut hidden, vec!["cotton_chest".into()], true);
    assert!(!listed_in_crafting("cotton_chest", &hidden));
    assert!(listed_in_crafting("cotton_cloth", &hidden));
}

#[test]
fn a_book_with_a_hidden_recipe_is_unticked() {
    let cotton = book("cotton", Quality::Common, true, &[
        "cotton_cloth",
        "cotton_chest",
    ]);
    assert!(!book_ticked(&cotton, &set(&["cotton_chest"])));
}

#[test]
fn unticking_a_book_hides_all_its_recipes() {
    let cotton = book("cotton", Quality::Common, true, &[
        "cotton_cloth",
        "cotton_chest",
    ]);
    let mut hidden = set(&[]);
    let (keys, hide) = toggle_book(&cotton, &hidden);
    apply(&mut hidden, keys, hide);
    assert_eq!(hidden, set(&["cotton_cloth", "cotton_chest"]));
}

#[test]
fn ticking_a_partly_hidden_book_shows_all_its_recipes_again() {
    let cotton = book("cotton", Quality::Common, true, &[
        "cotton_cloth",
        "cotton_chest",
    ]);
    let mut hidden = set(&["cotton_chest", "iron_chest"]);
    let (keys, hide) = toggle_book(&cotton, &hidden);
    apply(&mut hidden, keys, hide);
    assert_eq!(hidden, set(&["iron_chest"]));
}

fn real_books(known: &[&str]) -> Vec<Book> {
    let rbm = common::recipe::complete_recipe_book().read();
    books(
        &all_book_items(),
        &set(known),
        |key| rbm.get(key).map(|_| key.to_uppercase()),
        |item| format!("{:?}", item.item_definition_id()),
    )
}

#[test]
fn every_recipe_book_of_the_game_is_listed() {
    let books = real_books(&[]);
    assert!(books.len() >= 30, "only {} books", books.len());
    assert!(books.iter().any(|b| b.id == "common.items.recipes.default"));
    assert!(
        books
            .iter()
            .any(|b| b.id == "common.items.recipes.armor.cotton")
    );
    assert!(books.iter().all(|b| !b.known));
}

#[test]
fn real_books_are_in_tier_order() {
    let books = real_books(&[]);
    assert!(books.windows(2).all(|w| w[0].quality <= w[1].quality));
    assert_eq!(books.last().map(|b| b.quality), Some(Quality::Legendary));
}

#[test]
fn a_learned_book_is_marked_known() {
    let books = real_books(&["common.items.recipes.metal.iron"]);
    let iron = books
        .iter()
        .find(|b| b.id == "common.items.recipes.metal.iron")
        .unwrap();
    assert!(iron.known);
    assert_eq!(books.iter().filter(|b| b.known).count(), 1);
}

#[test]
fn a_book_lists_its_crafting_recipes_and_flags_weapon_components() {
    let books = real_books(&[]);
    let iron = books
        .iter()
        .find(|b| b.id == "common.items.recipes.metal.iron")
        .unwrap();
    assert_eq!(
        iron.recipes.first().map(|r| r.key.as_str()),
        Some("iron_ingot")
    );
    assert!(iron.recipes.iter().any(|r| r.key == "iron_chest"));
    assert!(iron.recipes.iter().all(|r| r.key != "iron_weapons"));
    assert!(iron.components);
    let food = books
        .iter()
        .find(|b| b.id == "common.items.recipes.food")
        .unwrap();
    assert!(!food.components);
}
