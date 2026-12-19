use super::*;
use common::{
    assets::{AssetExt, Ron},
    comp::{
        ability::SwordStance,
        skills::{AxeSkill, SwordSkill},
        tool::{Stats, ToolKind},
    },
};
use std::{collections::BTreeSet, path::Path};

fn load(specifier: &str) -> CharacterAbility {
    Ron::<CharacterAbility>::load_expect(specifier)
        .cloned()
        .into_inner()
}

fn close(a: f32, b: f32) -> bool { (a - b).abs() < 1e-3 }

fn twice_as_strong_and_fast() -> Stats {
    Stats {
        power: 2.0,
        effect_power: 2.0,
        speed: 2.0,
        ..Stats::one()
    }
}

#[test]
fn default_melee_shows_damage_range_and_duration() {
    let n = ability_numbers(&CharacterAbility::default());
    assert_eq!(n.damage, Some(StatRange::one(1.0)));
    assert_eq!(n.range, Some(StatRange::one(3.5)));
    assert_eq!(n.duration, Some(StatRange::one(1.0)));
    // Zero energy cost and zero poise are not shown.
    assert_eq!(n.energy, None);
    assert_eq!(n.poise, None);
    assert_eq!(n.energy_per_second, None);
}

#[test]
fn damage_follows_weapon_power_and_duration_follows_speed() {
    let base = load("common.abilities.hammer.heavy_whorl");
    assert!(matches!(base, CharacterAbility::BasicMelee { .. }));
    let n = ability_numbers(&base);
    let strong = ability_numbers(&base.adjusted_by_stats(twice_as_strong_and_fast()));
    let (d, d2) = (n.damage.unwrap(), strong.damage.unwrap());
    assert!(close(d2.max, d.max * 2.0), "{d:?} -> {d2:?}");
    let (t, t2) = (n.duration.unwrap(), strong.duration.unwrap());
    assert!(close(t2.max, t.max / 2.0), "{t:?} -> {t2:?}");
}

#[test]
fn charged_melee_shows_min_max() {
    let ability = load("common.abilities.hammer.wide_wallop");
    let CharacterAbility::ChargedMelee {
        melee_constructor, ..
    } = &ability
    else {
        panic!("wide_wallop is not a ChargedMelee");
    };
    let (base, _) = melee_kind_values(&melee_constructor.kind);
    let full = melee_constructor.clone().handle_scaling(1.0);
    let (charged, _) = melee_kind_values(&full.kind);
    let damage = ability_numbers(&ability).damage.unwrap();
    assert!(close(damage.min, base), "{damage:?}");
    assert!(close(damage.max, charged), "{damage:?}");
    assert!(damage.min < damage.max);
}

#[test]
fn combo_spans_its_strikes() {
    let ability = load("common.abilities.hammer.vigorous_bash");
    let CharacterAbility::ComboMelee2 { strikes, .. } = &ability else {
        panic!("vigorous_bash is not a ComboMelee2");
    };
    let expected = StatRange::span(
        strikes
            .iter()
            .map(|s| melee_kind_values(&s.melee_constructor.kind).0),
    );
    assert_eq!(ability_numbers(&ability).damage, expected);
}

#[test]
fn ranged_reads_the_projectile_damage() {
    let ability = load("common.abilities.bow.thorn_stake");
    let CharacterAbility::BasicRanged { projectile, .. } = &ability else {
        panic!("thorn_stake is not a BasicRanged");
    };
    let damage = projectile.attack.as_ref().unwrap().damage;
    assert_eq!(
        ability_numbers(&ability).damage,
        Some(StatRange::one(damage))
    );
}

#[test]
fn shockwave_reach_is_speed_times_duration() {
    let ability = load("common.abilities.hammer.tremor");
    let CharacterAbility::Shockwave {
        shockwave_speed,
        shockwave_duration,
        ..
    } = &ability
    else {
        panic!("tremor is not a Shockwave");
    };
    let range = ability_numbers(&ability).range.unwrap();
    assert!(close(range.max, shockwave_speed * shockwave_duration));
}

#[test]
fn format_range_keeps_one_decimal_at_most() {
    assert_eq!(format_range(StatRange::one(12.0)), "12");
    assert_eq!(format_range(StatRange::one(12.54)), "12.5");
    assert_eq!(format_range(StatRange::one(0.04)), "0");
    assert_eq!(
        format_range(StatRange {
            min: 12.0,
            max: 18.25
        }),
        "12-18.3"
    );
    // A span that rounds to one value is shown once.
    assert_eq!(
        format_range(StatRange {
            min: 3.0,
            max: 3.01
        }),
        "3"
    );
}

#[test]
fn span_of_nothing_is_none() {
    assert_eq!(StatRange::span([]), None);
    assert_eq!(
        StatRange::span([3.0, 1.0, 2.0]),
        Some(StatRange { min: 1.0, max: 3.0 })
    );
}

fn ability_files(dir: &Path, out: &mut Vec<String>, root: &Path) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            ability_files(&path, out, root);
        } else if path.extension().is_some_and(|e| e == "ron") {
            let rel = path.strip_prefix(root).unwrap().with_extension("");
            let parts: Vec<_> = rel.iter().map(|p| p.to_string_lossy()).collect();
            out.push(parts.join("."));
        }
    }
}

/// Every ability file of the game: the numbers are finite, not negative and
/// in order, and the files cover most of the `CharacterAbility` variants.
#[test]
fn every_ability_asset_gives_sane_numbers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
    let mut specifiers = Vec::new();
    ability_files(&root.join("common/abilities"), &mut specifiers, &root);
    let mut variants = BTreeSet::new();
    let mut checked = 0;
    for specifier in specifiers {
        // Manifests and other files in the folder are not abilities.
        let Ok(handle) = Ron::<CharacterAbility>::load(&specifier) else {
            continue;
        };
        let ability = handle.cloned().into_inner();
        let debug = format!("{ability:?}");
        variants.insert(
            debug
                .split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap_or_default()
                .to_owned(),
        );
        let n = ability_numbers(&ability);
        for value in [
            n.energy,
            n.energy_per_second,
            n.damage,
            n.poise,
            n.range,
            n.duration,
        ]
        .into_iter()
        .flatten()
        {
            assert!(
                value.min.is_finite() && value.max.is_finite(),
                "{specifier}: {n:?}"
            );
            assert!(
                value.min >= 0.0 && value.min <= value.max,
                "{specifier}: {n:?}"
            );
        }
        checked += 1;
    }
    assert!(checked > 300, "only {checked} ability files checked");
    assert!(variants.len() >= 25, "variants seen: {variants:?}");
}

fn sword_tree(ability_id: &str, skill: Skill, stance: Option<&Stance>) -> Option<String> {
    let map = AbilityMap::load().read();
    let set = map
        .get_ability_set(&AbilitySpec::Tool(ToolKind::Sword))
        .expect("sword ability set");
    skill_tree_entry(
        set,
        ability_id,
        skill,
        &Inventory::with_empty(),
        stance,
        None,
        None,
    )
    .map(|item| item.id.clone())
}

#[test]
fn locked_skill_tree_ability_follows_the_stance() {
    let crescent = Skill::Sword(SwordSkill::CrescentSlash);
    let pseudo = "veloren.core.pseudo_abilities.sword.crescent_slash";
    assert_eq!(
        sword_tree(pseudo, crescent, None).as_deref(),
        Some("common.abilities.sword.basic_crescent_slash")
    );
    let agile = Stance::Sword(SwordStance::Agile);
    assert_eq!(
        sword_tree(pseudo, crescent, Some(&agile)).as_deref(),
        Some("common.abilities.sword.agile_crescent_slash")
    );
}

#[test]
fn skill_tree_icon_with_a_combo_version_shows_its_own_ability() {
    let map = AbilityMap::load().read();
    let set = map
        .get_ability_set(&AbilitySpec::Tool(ToolKind::Axe))
        .expect("axe ability set");
    let inv = Inventory::with_empty();
    let find = |id, skill| {
        skill_tree_entry(set, id, Skill::Axe(skill), &inv, None, None, None)
            .map(|item| item.id.clone())
    };
    // Execute and Maelstrom share one slot; Maelstrom needs a combo of 30.
    let execute = "common.abilities.axe.execute";
    let maelstrom = "common.abilities.axe.maelstrom";
    assert_eq!(find(execute, AxeSkill::Execute).as_deref(), Some(execute));
    assert_eq!(
        find(maelstrom, AxeSkill::Maelstrom).as_deref(),
        Some(maelstrom)
    );
}

#[test]
fn base_numbers_without_a_weapon_of_the_kind() {
    let (ability, base) = skill_tree_ability(
        Skill::Sword(SwordSkill::AgileQuickDraw),
        "common.abilities.sword.agile_quick_draw",
        &Inventory::with_empty(),
        &SkillSet::default(),
        None,
        None,
        None,
    )
    .expect("quick draw from the base sword set");
    assert!(base);
    let numbers = ability_numbers(&ability);
    assert!(numbers.damage.is_some(), "{numbers:?}");
    assert!(numbers.energy.is_some(), "{numbers:?}");
}

/// Every ability icon of the diary skill trees finds its ability, so its
/// tooltip shows numbers even while it is locked.
#[test]
fn every_skill_tree_icon_finds_its_ability() {
    let source = include_str!("../diary.rs");
    let mut icons = 0;
    for block in source.split("SkillIcon::Ability {").skip(1) {
        // Only the fields of this icon.
        let block = block.split('}').next().unwrap_or_default();
        let field = |name: &str, end: &str| {
            let start = block.find(name)? + name.len();
            let len = block[start..].find(end)?;
            Some(block[start..start + len].to_owned())
        };
        let (Some(skill), Some(ability_id)) =
            (field("skill: Skill::", "),"), field("ability_id: \"", "\""))
        else {
            continue;
        };
        // `Sword(SwordSkill::CrescentSlash` -> `Sword(CrescentSlash)`
        let (group, name) = skill.split_once('(').expect("Group(GroupSkill::Name");
        let name = name.rsplit("::").next().expect("skill name");
        let skill: Skill = ron::from_str(&format!("{group}({name})"))
            .unwrap_or_else(|e| panic!("{group}({name}): {e}"));
        icons += 1;
        let found = skill_tree_ability(
            skill,
            &ability_id,
            &Inventory::with_empty(),
            &SkillSet::default(),
            None,
            None,
            None,
        );
        let (ability, base) =
            found.unwrap_or_else(|| panic!("{ability_id} ({skill:?}) not in its ability set"));
        assert!(base);
        let _ = ability_numbers(&ability);
    }
    assert!(
        icons > 70,
        "only {icons} skill tree icons found in diary.rs"
    );
}
