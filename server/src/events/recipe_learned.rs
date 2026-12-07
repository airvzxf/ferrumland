//! Chat message when a recipe book is used (#150): the book's name and the
//! recipes it taught, or that they were already known and the book stays.

use common::{
    comp::{
        self, Content, Item,
        item::{ItemDesc, ItemI18n, ItemKind},
    },
    recipe::RecipeBookManifest,
};
use common_net::msg::ServerGeneral;

#[cfg(test)] mod tests;

/// What the chat says about one recipe book, worked out before the book is
/// moved into the recipe book or back to its slot.
pub struct RecipeBookText {
    book: Content,
    recipes: Vec<Content>,
}

impl RecipeBookText {
    pub fn new(book: &Item, rbm: &RecipeBookManifest) -> Self {
        let item_i18n = ItemI18n::new_expect();
        Self {
            book: book.i18n(&item_i18n).0,
            recipes: recipe_names(book, rbm, &item_i18n),
        }
    }

    /// The book was learned: its name and the list of recipes.
    pub fn learned(self) -> ServerGeneral {
        let content = match recipe_list(self.recipes) {
            Some(recipes) => Content::localized_with_args("recipe-book-learned", [
                ("book", self.book),
                ("recipes", recipes),
            ]),
            None => {
                Content::localized_with_args("recipe-book-learned-empty", [("book", self.book)])
            },
        };
        chat(content)
    }

    /// The recipes were already known, so the book went back to its slot.
    pub fn known(self) -> ServerGeneral {
        chat(Content::localized_with_args("recipe-book-known", [(
            "book", self.book,
        )]))
    }
}

fn chat(content: Content) -> ServerGeneral {
    ServerGeneral::server_msg(comp::ChatType::CommandInfo, content)
}

/// The name of what each recipe of the book makes, once per item, in the
/// book's order.
fn recipe_names(book: &Item, rbm: &RecipeBookManifest, item_i18n: &ItemI18n) -> Vec<Content> {
    let ItemKind::RecipeGroup { recipes } = &*book.kind() else {
        return Vec::new();
    };
    let mut seen = Vec::new();
    recipes
        .iter()
        .filter_map(|key| rbm.get(key))
        .filter_map(|recipe| {
            let output = &recipe.output.0;
            let id = output.id().to_owned();
            if seen.contains(&id) {
                None
            } else {
                seen.push(id);
                Some(output.i18n(item_i18n).0)
            }
        })
        .collect()
}

/// Joins recipe names into one list that each client reads in its own
/// language.
fn recipe_list(names: impl IntoIterator<Item = Content>) -> Option<Content> {
    names.into_iter().reduce(|recipes, recipe| {
        Content::localized_with_args("recipe-book-list", [
            ("recipes", recipes),
            ("recipe", recipe),
        ])
    })
}
