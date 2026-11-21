//! Rules of the Diary's Recipes section (#21, #22, #23): every recipe book in
//! tier order, each one expandable into the recipes it teaches, with checkboxes
//! that hide learned recipes from the crafting window.

use common::comp::item::{Item, ItemKind, Quality};
use std::collections::HashSet;

/// A recipe the crafting window lists, as taught by a book.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    /// Key in the recipe book manifest, the one the crafting window uses.
    pub key: String,
    pub title: String,
}

/// A recipe book, learned or not.
#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    /// Item definition id, which stays the same in every language.
    pub id: String,
    pub title: String,
    pub quality: Quality,
    pub known: bool,
    /// Recipes in the order the book lists them.
    pub recipes: Vec<Recipe>,
    /// Whether it also teaches weapon components, which the crafting window
    /// shows as "modular weapon" entries instead of recipes of their own.
    pub components: bool,
}

/// One line of the two-page book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Book(usize),
    Recipe(usize, usize),
    Components(usize),
}

/// Lines on each page; the book shows two pages at once.
pub const LINES_PER_PAGE: usize = 18;
pub const LINES_PER_SPREAD: usize = 2 * LINES_PER_PAGE;

/// Every recipe book in the game's assets, learned or not.
pub fn all_book_items() -> Vec<Item> {
    Item::new_from_asset_glob("common.items.recipes.*").unwrap_or_default()
}

/// Builds the books from the recipe book items. `known` holds the ids of the
/// books the player learned, `recipe_title` names a crafting recipe by its key
/// (`None` for weapon components) and `title` names a book.
pub fn books(
    items: &[Item],
    known: &HashSet<String>,
    recipe_title: impl Fn(&str) -> Option<String>,
    title: impl Fn(&Item) -> String,
) -> Vec<Book> {
    let mut books: Vec<_> = items
        .iter()
        .filter_map(|item| {
            let ItemKind::RecipeGroup { recipes: keys } = &*item.kind() else {
                return None;
            };
            let id = item.item_definition_id().itemdef_id()?.to_string();
            let mut recipes = Vec::new();
            let mut components = false;
            for key in keys {
                match recipe_title(key) {
                    Some(title) => recipes.push(Recipe {
                        key: key.clone(),
                        title,
                    }),
                    None => components = true,
                }
            }
            Some(Book {
                known: known.contains(&id),
                id,
                title: title(item),
                quality: item.quality(),
                recipes,
                components,
            })
        })
        .collect();
    order(&mut books);
    books
}

/// Most basic tier first, then by name (#21).
pub fn order(books: &mut [Book]) {
    books.sort_by(|a, b| (a.quality, &a.title).cmp(&(b.quality, &b.title)));
}

/// The book's lines: every book, followed by its recipes when it is expanded
/// (#22).
pub fn lines(books: &[Book], expanded: &HashSet<String>) -> Vec<Line> {
    let mut lines = Vec::new();
    for (b, book) in books.iter().enumerate() {
        lines.push(Line::Book(b));
        if expanded.contains(&book.id) {
            lines.extend((0..book.recipes.len()).map(|r| Line::Recipe(b, r)));
            if book.components {
                lines.push(Line::Components(b));
            }
        }
    }
    lines
}

/// Index of the last two-page spread for `lines` lines.
pub fn last_spread(lines: usize) -> usize { lines.saturating_sub(1) / LINES_PER_SPREAD }

/// Where line `index` of a spread goes: `(right page, row)`.
pub fn slot(index: usize) -> (bool, usize) { (index >= LINES_PER_PAGE, index % LINES_PER_PAGE) }

/// A book's checkbox is ticked while none of its recipes is hidden (#23).
pub fn book_ticked(book: &Book, hidden: &HashSet<String>) -> bool {
    book.recipes.iter().all(|r| !hidden.contains(&r.key))
}

/// Clicking a book's checkbox hides all its recipes when it was ticked, or
/// shows them all when it wasn't: `(keys, hide)`.
pub fn toggle_book(book: &Book, hidden: &HashSet<String>) -> (Vec<String>, bool) {
    (
        book.recipes.iter().map(|r| r.key.clone()).collect(),
        book_ticked(book, hidden),
    )
}

/// Applies a checkbox click to the set of hidden recipes.
pub fn apply(hidden: &mut HashSet<String>, keys: Vec<String>, hide: bool) {
    for key in keys {
        if hide {
            hidden.insert(key);
        } else {
            hidden.remove(&key);
        }
    }
}

/// Whether the crafting window lists the recipe `key` (#23).
pub fn listed_in_crafting(key: &str, hidden: &HashSet<String>) -> bool { !hidden.contains(key) }

#[cfg(test)] mod tests;
