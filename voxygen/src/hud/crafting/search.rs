//! What the crafting search matches: the crafted item or the recipes that use
//! it as an ingredient (#20), and searching by dropping an item on the window
//! (#19).

/// What the search words are compared with.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum SearchMode {
    /// The item the recipe makes.
    #[default]
    Result,
    /// The items the recipe uses.
    Ingredient,
}

impl SearchMode {
    pub fn toggled(self) -> Self {
        match self {
            Self::Result => Self::Ingredient,
            Self::Ingredient => Self::Result,
        }
    }

    /// Text of the toggle button next to the search box.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Result => "hud-crafting-search_mode-result",
            Self::Ingredient => "hud-crafting-search_mode-ingredient",
        }
    }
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

/// The mode the toggle shows for `text`.
pub fn effective_mode(text: &str, mode: SearchMode) -> SearchMode {
    parse(&text.to_lowercase(), mode).mode
}

/// Clicking the toggle: the new search text, without an `input:` prefix, and
/// the new mode.
pub fn toggle(text: &str, mode: SearchMode) -> (String, SearchMode) {
    let shown = effective_mode(text, mode);
    let text = match text.split_once(':') {
        Some((filter, rest)) if filter.eq_ignore_ascii_case(INPUT_FILTER) => rest,
        _ => text,
    };
    (text.to_string(), shown.toggled())
}

/// Dropping the item called `name` on the window (#19) or clicking it as a
/// recipe's output (#50): search the recipes that use it.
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

/// conrod's text box always wraps a line too long for it. Where the part of
/// `text` shown in the box starts: its end, as much as `fits` the box, so
/// the text scrolls inside the box as the player types.
pub fn visible_from(text: &str, fits: impl Fn(&str) -> bool) -> usize {
    text.char_indices()
        .map(|(i, _)| i)
        .find(|i| fits(&text[*i..]))
        .unwrap_or(text.len())
}

/// The whole search once the player edits the part shown from `from`, on a
/// single line.
pub fn edited(text: &str, from: usize, visible: &str) -> String {
    let mut whole = text.get(..from).unwrap_or(text).to_string();
    whole.extend(visible.chars().filter(|c| *c != '\n'));
    whole
}

#[cfg(test)] mod tests;
