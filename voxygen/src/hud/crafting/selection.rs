//! Which recipe the crafting window shows in its details panel.

/// Recipe selected after a click on `clicked`. The list works like radio
/// buttons: a click always selects, even on the recipe already selected, so the
/// details panel never goes empty (#17).
pub fn after_click(_selected: Option<&str>, clicked: &str) -> String { clicked.to_string() }

/// Recipe to show after the list is (re)built. On `reset` (the window opened or
/// the tab changed) the first recipe of the list; otherwise the selection
/// stays, and an empty selection takes the first recipe (#18).
pub fn keep_or_first(selected: Option<&str>, reset: bool, first: Option<&str>) -> Option<String> {
    match selected {
        Some(selected) if !reset => Some(selected),
        _ => first,
    }
    .map(str::to_string)
}

#[cfg(test)] mod tests;
