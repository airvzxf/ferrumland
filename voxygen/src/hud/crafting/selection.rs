//! Which recipe the crafting window shows in its details panel.

/// Recipe selected after a click on `clicked`. The list works like radio
/// buttons: a click always selects, even on the recipe already selected, so the
/// details panel never goes empty (#17).
pub fn after_click(_selected: Option<&str>, clicked: &str) -> String { clicked.to_string() }

#[cfg(test)] mod tests;
