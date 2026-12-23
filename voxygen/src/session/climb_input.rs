//! Letting go of a wall and turning automatic climbing off (ferrumland #80).
//!
//! The player's character starts climbing on its own when it walks into a
//! wall in the air. Two things keep it off the wall here:
//! - the crouch key lets go of a wall: the character drops straight down and
//!   does not grab the same wall again while the player keeps pushing towards
//!   it;
//! - with automatic climbing turned off, the character climbs only while the
//!   hold-to-climb key is down.

use vek::{Vec2, Vec3};

#[derive(Default)]
pub struct ClimbInput {
    /// Horizontal direction towards the wall the player let go of, kept while
    /// they push towards it in the air.
    released_from: Option<Vec2<f32>>,
}

impl ClimbInput {
    /// The player let go of the wall in `wall_dir` (the direction towards the
    /// wall, as `PhysicsState::on_wall` gives it).
    pub fn let_go(&mut self, wall_dir: Vec3<f32>) { self.released_from = Some(wall_dir.xy()); }

    /// Whether the character must stay off walls this tick.
    ///
    /// The release of a wall ends when the character lands or the player stops
    /// pushing towards that wall. Losing contact with the wall does not end
    /// it: a falling character can leave the wall for a moment and would grab
    /// it again.
    pub fn blocked(
        &mut self,
        auto_climb: bool,
        hold_key: bool,
        on_ground: bool,
        move_dir: Vec2<f32>,
    ) -> bool {
        if let Some(wall) = self.released_from
            && (on_ground || move_dir.dot(wall) <= 0.0)
        {
            self.released_from = None;
        }
        self.released_from.is_some() || (!auto_climb && !hold_key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALL: Vec3<f32> = Vec3::new(1.0, 0.0, 0.0);
    const TOWARDS_WALL: Vec2<f32> = Vec2::new(1.0, 0.0);
    const AWAY_FROM_WALL: Vec2<f32> = Vec2::new(-1.0, 0.0);
    const ALONG_WALL: Vec2<f32> = Vec2::new(0.0, 1.0);

    fn released() -> ClimbInput {
        let mut climb = ClimbInput::default();
        climb.let_go(WALL);
        climb
    }

    #[test]
    fn auto_climb_climbs_without_a_key() {
        let mut climb = ClimbInput::default();
        assert!(!climb.blocked(true, false, false, TOWARDS_WALL));
    }

    #[test]
    fn without_auto_climb_the_hold_key_climbs() {
        let mut climb = ClimbInput::default();
        assert!(climb.blocked(false, false, false, TOWARDS_WALL));
        assert!(!climb.blocked(false, true, false, TOWARDS_WALL));
    }

    #[test]
    fn letting_go_stays_off_the_wall_while_pushing_towards_it() {
        let mut climb = released();
        assert!(climb.blocked(true, false, false, TOWARDS_WALL));
        assert!(climb.blocked(true, false, false, TOWARDS_WALL));
    }

    #[test]
    fn letting_go_beats_the_hold_key() {
        let mut climb = released();
        assert!(climb.blocked(false, true, false, TOWARDS_WALL));
    }

    #[test]
    fn landing_ends_the_release() {
        let mut climb = released();
        assert!(!climb.blocked(true, false, true, TOWARDS_WALL));
        assert!(!climb.blocked(true, false, false, TOWARDS_WALL));
    }

    #[test]
    fn stopping_the_push_ends_the_release() {
        let mut climb = released();
        assert!(!climb.blocked(true, false, false, Vec2::zero()));
        assert!(!climb.blocked(true, false, false, TOWARDS_WALL));
    }

    #[test]
    fn turning_away_or_along_the_wall_ends_the_release() {
        let mut climb = released();
        assert!(!climb.blocked(true, false, false, AWAY_FROM_WALL));

        let mut climb = released();
        assert!(!climb.blocked(true, false, false, ALONG_WALL));
    }

    #[test]
    fn auto_climb_off_still_blocks_after_the_release_ends() {
        let mut climb = released();
        assert!(climb.blocked(false, false, true, TOWARDS_WALL));
    }
}
