//! Complete skill trees stop gaining experience.
//!
//! A tree is complete when the skill points earned in it pay for every skill
//! of the tree. Experience that would go to a complete tree is shared among
//! the other trees instead, and none is given when every tree is complete.
//!
//! The cap is applied before experience is added, never inside
//! `SkillGroup::add_experience`: persistence rebuilds the skill points from
//! the stored experience with that function, so capping there would change
//! the rebuilt points and force a respec on characters that already have
//! spare points. Those characters keep their points; they just stop earning
//! more in that tree.

use common::comp::{SkillGroupKind, SkillSet};
use hashbrown::HashSet;

/// Returns true when the points earned in `kind` already pay for its whole
/// tree. Groups without a tree definition are never complete.
pub fn tree_complete(skill_set: &SkillSet, kind: SkillGroupKind) -> bool {
    let total = kind.total_skill_point_cost();
    total > 0 && skill_set.earned_sp(kind) >= total
}

/// Removes the complete trees from the pools that would share experience.
pub fn retain_open_trees(skill_set: &SkillSet, pools: &mut HashSet<SkillGroupKind>) {
    pools.retain(|kind| !tree_complete(skill_set, *kind));
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::comp::item::tool::ToolKind;

    const PICK: SkillGroupKind = SkillGroupKind::Weapon(ToolKind::Pick);

    fn with_points(kind: SkillGroupKind, points: u16) -> SkillSet {
        let mut skill_set = SkillSet::default();
        skill_set.add_skill_points(kind, points);
        skill_set
    }

    #[test]
    fn new_tree_is_open() {
        assert!(!tree_complete(
            &SkillSet::default(),
            SkillGroupKind::General
        ));
    }

    #[test]
    fn tree_one_point_short_is_open() {
        let total = SkillGroupKind::General.total_skill_point_cost();
        let skill_set = with_points(SkillGroupKind::General, total - 1);
        assert!(!tree_complete(&skill_set, SkillGroupKind::General));
    }

    #[test]
    fn tree_with_all_points_is_complete() {
        let total = SkillGroupKind::General.total_skill_point_cost();
        let skill_set = with_points(SkillGroupKind::General, total);
        assert!(tree_complete(&skill_set, SkillGroupKind::General));
    }

    #[test]
    fn complete_tree_leaves_the_pools() {
        let total = SkillGroupKind::General.total_skill_point_cost();
        let skill_set = with_points(SkillGroupKind::General, total);
        let mut pools = HashSet::from([SkillGroupKind::General, PICK]);
        retain_open_trees(&skill_set, &mut pools);
        assert_eq!(pools, HashSet::from([PICK]));
    }

    #[test]
    fn spare_points_are_kept() {
        let total = SkillGroupKind::General.total_skill_point_cost();
        let skill_set = with_points(SkillGroupKind::General, total + 3);
        assert!(tree_complete(&skill_set, SkillGroupKind::General));
        assert_eq!(skill_set.earned_sp(SkillGroupKind::General), total + 3);
    }
}
