//! Which recipes the crafting window lists, depending on the crafting station
//! it was opened from.

use common::terrain::SpriteKind;

/// Whether a recipe made at `recipe_station` (`None`: anywhere) is listed when
/// the window is open at the station `at` (`None`: opened with the key). At a
/// station only its own recipes are listed, in every tab (#12).
pub fn listed(recipe_station: Option<SpriteKind>, at: Option<SpriteKind>) -> bool {
    at.is_none_or(|at| recipe_station == Some(at))
}

#[cfg(test)] mod tests;
