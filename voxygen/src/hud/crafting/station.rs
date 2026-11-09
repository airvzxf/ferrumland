//! Which recipes the crafting window lists, depending on the crafting station
//! it was opened from.

use common::terrain::SpriteKind;

/// Whether a recipe made at `recipe_station` (`None`: anywhere) is listed when
/// the window is open at the station `at` (`None`: opened with the key). At a
/// station only its own recipes are listed, in every tab (#12). Away from
/// stations, recipes that need one are listed only while
/// `show_station_recipes` is on (#14).
pub fn listed(
    recipe_station: Option<SpriteKind>,
    at: Option<SpriteKind>,
    show_station_recipes: bool,
) -> bool {
    match at {
        Some(at) => recipe_station == Some(at),
        None => recipe_station.is_none() || show_station_recipes,
    }
}

#[cfg(test)] mod tests;
