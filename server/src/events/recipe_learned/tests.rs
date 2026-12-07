use super::*;
use common::{comp::item::ItemDesc, recipe::RecipeBookManifest};

fn charms_book() -> Item { Item::new_from_asset_expect("common.items.recipes.charms") }

#[test]
fn recipe_list_nests_one_name_at_a_time() {
    let name = |name: &str| Content::Key(name.to_owned());
    assert_eq!(recipe_list([]), None);
    assert_eq!(recipe_list([name("a")]), Some(name("a")));

    let Some(Content::Localized { key, args, .. }) = recipe_list([name("a"), name("b")]) else {
        panic!("two recipes must be joined by a localized list");
    };
    assert_eq!(key, "recipe-book-list");
    assert_eq!(args["recipes"], name("a").into());
    assert_eq!(args["recipe"], name("b").into());
}

/// The charms book teaches three recipes, one per charm.
#[test]
fn charms_book_lists_what_its_recipes_make() {
    let rbm = RecipeBookManifest::load().read();
    let book = charms_book();
    let ItemKind::RecipeGroup { recipes } = &*book.kind() else {
        panic!("the charms book is not a recipe group");
    };
    let expected: Vec<_> = recipes
        .iter()
        .map(|key| {
            rbm.get(key)
                .unwrap_or_else(|| panic!("{key} is not a recipe"))
                .output
                .0
                .i18n(&ItemI18n::new_expect())
                .0
        })
        .collect();
    assert_eq!(expected.len(), 3);
    assert_eq!(recipe_names(&book, &rbm, &ItemI18n::new_expect()), expected);
}

#[test]
fn a_book_without_known_recipes_lists_nothing() {
    let rbm = RecipeBookManifest::load().read();
    let apple = Item::new_from_asset_expect("common.items.food.apple");
    assert!(recipe_names(&apple, &rbm, &ItemI18n::new_expect()).is_empty());
}

fn chat_key(msg: ServerGeneral) -> String {
    let ServerGeneral::ChatMsg(msg) = msg else {
        panic!("not a chat message");
    };
    assert!(matches!(msg.chat_type, comp::ChatType::CommandInfo));
    let Content::Localized { key, .. } = msg.content() else {
        panic!("not a localized message");
    };
    key.clone()
}

#[test]
fn learned_and_known_use_their_own_messages() {
    let rbm = RecipeBookManifest::load().read();
    let book = charms_book();
    assert_eq!(
        chat_key(RecipeBookText::new(&book, &rbm).learned()),
        "recipe-book-learned"
    );
    assert_eq!(
        chat_key(RecipeBookText::new(&book, &rbm).known()),
        "recipe-book-known"
    );
}
