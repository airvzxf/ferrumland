//! What the crafting search matches: the crafted item or the recipes that use
//! it as an ingredient, and searching by dropping an item on the window (#19).

/// What the search words are compared with.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum SearchMode {
    /// The item the recipe makes.
    #[default]
    Result,
    /// The items the recipe uses.
    Ingredient,
}

/// The hidden prefix upstream uses for ingredient searches; it still works.
const INPUT_FILTER: &str = "input";

/// The parsed search text.
#[derive(Debug, PartialEq, Eq)]
pub struct Query<'a> {
    pub mode: SearchMode,
    /// Every word must be part of the name.
    pub words: Vec<&'a str>,
    /// A `filter:` prefix other than `input:`: nothing matches, as upstream.
    pub unknown_filter: bool,
}

/// Parses the lowercase search `text` with the toggle on `mode`. `input:`
/// forces [`SearchMode::Ingredient`].
pub fn parse(text: &str, mode: SearchMode) -> Query<'_> {
    match text.split_once(':') {
        Some((filter, rest)) => Query {
            mode: if filter == INPUT_FILTER {
                SearchMode::Ingredient
            } else {
                mode
            },
            words: rest.split_whitespace().collect(),
            unknown_filter: filter != INPUT_FILTER,
        },
        None => Query {
            mode,
            words: text.split_whitespace().collect(),
            unknown_filter: false,
        },
    }
}

/// Dropping the item called `name` on the window: search the recipes that
/// use it (#19).
pub fn dropped(name: &str) -> (String, SearchMode) { (name.to_string(), SearchMode::Ingredient) }

/// Whether releasing a drag searches for the dragged item: an inventory item
/// released this frame over the window, but not over a slot (an input slot
/// takes the item instead).
pub fn drop_searches(
    from_inventory: bool,
    released: bool,
    over_window: bool,
    over_slot: bool,
) -> bool {
    from_inventory && released && over_window && !over_slot
}

#[cfg(test)] mod tests;
