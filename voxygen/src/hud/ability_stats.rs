//! Real numbers in the ability tooltips (#86): energy, damage, poise, range
//! and duration of a [`CharacterAbility`].
//!
//! The ability comes from the equipped item, so it is already scaled by the
//! weapon stats (power, speed, effect power, energy efficiency) and by the
//! skill tree. Damage and poise are the base values, before the target's
//! armour, precision or buffs. Charged, scaled and combo abilities show a
//! "min-max" span.

use common::{
    comp::{
        Buffs, Combo, Inventory, SkillSet, Stance,
        ability::{Ability, CharacterAbility},
        item::{
            ItemKind,
            tool::{AbilityItem, AbilityKind, AbilityMap, AbilitySet, AbilitySpec},
        },
        melee::{MeleeConstructor, MeleeConstructorKind},
        projectile::ProjectileConstructor,
        skills::Skill,
        skillset::SkillGroupKind,
        slot::EquipSlot,
    },
    states::finisher_melee::ScalingTarget,
};
use i18n::{Localization, fluent_args};
use std::borrow::Cow;

#[cfg(test)] mod tests;

/// A value, or the span between the lowest and the highest one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatRange {
    pub min: f32,
    pub max: f32,
}

impl StatRange {
    pub fn one(value: f32) -> Self {
        Self {
            min: value,
            max: value,
        }
    }

    /// Span of the given values, `None` when there are none.
    pub fn span(values: impl IntoIterator<Item = f32>) -> Option<Self> {
        values.into_iter().fold(None, |acc, v| {
            Some(match acc {
                None => Self::one(v),
                Some(r) => Self {
                    min: r.min.min(v),
                    max: r.max.max(v),
                },
            })
        })
    }

    fn merge(a: Option<Self>, b: Option<Self>) -> Option<Self> {
        Self::span([a, b].into_iter().flatten().flat_map(|r| [r.min, r.max]))
    }

    /// Keeps the value only when it is worth showing (above zero).
    fn positive(self) -> Option<Self> { (self.max > f32::EPSILON).then_some(self) }
}

/// The numbers shown under an ability's description.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AbilityNumbers {
    /// Energy needed to start it.
    pub energy: Option<StatRange>,
    /// Energy spent each second while it is held or charged.
    pub energy_per_second: Option<StatRange>,
    pub damage: Option<StatRange>,
    pub poise: Option<StatRange>,
    /// Reach in blocks: melee range, radius or how far a shockwave travels.
    pub range: Option<StatRange>,
    /// Seconds from pressing the key to the end of the move.
    pub duration: Option<StatRange>,
}

impl AbilityNumbers {
    pub fn is_empty(&self) -> bool { *self == Self::default() }
}

#[derive(Clone, Copy, Debug, Default)]
struct Hit {
    damage: Option<StatRange>,
    poise: Option<StatRange>,
    range: Option<StatRange>,
}

impl Hit {
    fn merge(self, other: Self) -> Self {
        Self {
            damage: StatRange::merge(self.damage, other.damage),
            poise: StatRange::merge(self.poise, other.poise),
            range: StatRange::merge(self.range, other.range),
        }
    }

    fn fixed(damage: f32, poise: f32, range: f32) -> Self {
        Self {
            damage: Some(StatRange::one(damage)),
            poise: Some(StatRange::one(poise)),
            range: Some(StatRange::one(range)),
        }
    }
}

fn melee_kind_values(kind: &MeleeConstructorKind) -> (f32, f32) {
    use MeleeConstructorKind::*;
    match *kind {
        Slash { damage, poise, .. }
        | Stab { damage, poise, .. }
        | Sear { damage, poise, .. }
        | Bash { damage, poise, .. }
        | Hook { damage, poise, .. }
        | SonicWave { damage, poise, .. } => (damage, poise),
        NecroticVortex { damage, .. } => (damage, 0.0),
    }
}

/// Melee hit, scaled between the fractions `lo` and `hi` when the attack
/// grows (charge, dive speed or combo spent); a fixed hit otherwise.
fn melee_hit(melee: &MeleeConstructor, lo: f32, hi: f32) -> Hit {
    let at = |scaling: f32| {
        let m = if melee.scaled.is_some() {
            melee.clone().handle_scaling(scaling)
        } else {
            melee.clone()
        };
        let (damage, poise) = melee_kind_values(&m.kind);
        Hit::fixed(damage, poise, m.range)
    };
    at(lo).merge(at(hi))
}

/// Projectile hit, scaled between the fractions `lo` and `hi` of the charge.
fn projectile_hit(projectile: &ProjectileConstructor, lo: f32, hi: f32) -> Hit {
    let at = |scaling: f32| {
        let p = if projectile.scaled.is_some() && projectile.attack.is_some() {
            projectile.clone().handle_scaling(scaling)
        } else {
            projectile.clone()
        };
        p.attack.map_or_else(Hit::default, |a| Hit {
            damage: Some(StatRange::one(a.damage)),
            poise: a.poise.map(StatRange::one),
            range: None,
        })
    };
    at(lo).merge(at(hi))
}

fn area_hit(damage: f32, poise: f32, reach: f32) -> Hit { Hit::fixed(damage, poise, reach) }

/// The numbers of one ability. Every variant is listed on purpose (no `_`
/// arm): a new upstream variant fails to compile until it is described here.
pub fn ability_numbers(ability: &CharacterAbility) -> AbilityNumbers {
    use CharacterAbility::*;

    let mut drain = 0.0;
    let mut duration: Option<StatRange> = None;
    let secs = |phases: &[f32]| Some(StatRange::one(phases.iter().sum()));

    let hit = match ability {
        BasicMelee {
            buildup_duration,
            swing_duration,
            recover_duration,
            melee_constructor,
            ..
        }
        | RiposteMelee {
            buildup_duration,
            swing_duration,
            recover_duration,
            melee_constructor,
            ..
        }
        | RapidMelee {
            buildup_duration,
            swing_duration,
            recover_duration,
            melee_constructor,
            ..
        } => {
            duration = secs(&[*buildup_duration, *swing_duration, *recover_duration]);
            melee_hit(melee_constructor, 0.0, 0.0)
        },
        FinisherMelee {
            buildup_duration,
            swing_duration,
            recover_duration,
            melee_constructor,
            scaling,
            ..
        } => {
            duration = secs(&[*buildup_duration, *swing_duration, *recover_duration]);
            // With the minimum combo the factor is 1, and it grows up to
            // `max_factor` with more combo.
            match scaling {
                Some(s) if matches!(s.target, ScalingTarget::Attack) => {
                    melee_hit(melee_constructor, 1.0, s.max_factor)
                },
                _ => melee_hit(melee_constructor, 0.0, 0.0),
            }
        },
        DashMelee {
            energy_drain,
            buildup_duration,
            charge_duration,
            swing_duration,
            recover_duration,
            melee_constructor,
            ..
        } => {
            drain = *energy_drain;
            duration = secs(&[
                *buildup_duration,
                *charge_duration,
                *swing_duration,
                *recover_duration,
            ]);
            melee_hit(melee_constructor, 0.0, 1.0)
        },
        ChargedMelee {
            energy_drain,
            buildup_strike,
            charge_duration,
            swing_duration,
            recover_duration,
            melee_constructor,
            ..
        } => {
            drain = *energy_drain;
            let strike_time = buildup_strike.as_ref().map_or(0.0, |(t, _)| *t);
            duration = secs(&[
                strike_time,
                *charge_duration,
                *swing_duration,
                *recover_duration,
            ]);
            let charged = melee_hit(melee_constructor, 0.0, 1.0);
            match buildup_strike {
                Some((_, strike)) => charged.merge(melee_hit(strike, 0.0, 0.0)),
                None => charged,
            }
        },
        DiveMelee {
            buildup_duration,
            movement_duration,
            swing_duration,
            recover_duration,
            melee_constructor,
            max_scaling,
            ..
        } => {
            duration = secs(&[
                buildup_duration.unwrap_or(0.0),
                *movement_duration,
                *swing_duration,
                *recover_duration,
            ]);
            melee_hit(melee_constructor, 0.0, *max_scaling)
        },
        LeapMelee {
            buildup_duration,
            movement_duration,
            swing_duration,
            recover_duration,
            melee_constructor,
            ..
        } => {
            duration = secs(&[
                *buildup_duration,
                *movement_duration,
                *swing_duration,
                *recover_duration,
            ]);
            melee_hit(melee_constructor, 0.0, 0.0)
        },
        ComboMelee2 { strikes, .. } => {
            duration = StatRange::span(
                strikes
                    .iter()
                    .map(|s| s.buildup_duration + s.swing_duration + s.recover_duration),
            );
            strikes
                .iter()
                .map(|s| melee_hit(&s.melee_constructor, 0.0, 0.0))
                .reduce(Hit::merge)
                .unwrap_or_default()
        },
        BasicRanged {
            buildup_duration,
            recover_duration,
            projectile,
            ..
        } => {
            duration = secs(&[*buildup_duration, *recover_duration]);
            projectile_hit(projectile, 0.0, 0.0)
        },
        RapidRanged {
            buildup_duration,
            shoot_duration,
            recover_duration,
            projectile,
            ..
        } => {
            duration = secs(&[*buildup_duration, *shoot_duration, *recover_duration]);
            projectile_hit(projectile, 0.0, 0.0)
        },
        ChargedRanged {
            energy_drain,
            buildup_duration,
            charge_duration,
            recover_duration,
            projectile,
            ..
        } => {
            drain = *energy_drain;
            duration = secs(&[*buildup_duration, *charge_duration, *recover_duration]);
            projectile_hit(projectile, 0.0, 1.0)
        },
        Throw {
            energy_drain,
            buildup_duration,
            charge_duration,
            throw_duration,
            recover_duration,
            projectile,
            ..
        } => {
            drain = *energy_drain;
            duration = secs(&[
                *buildup_duration,
                *charge_duration,
                *throw_duration,
                *recover_duration,
            ]);
            projectile_hit(projectile, 0.0, 1.0)
        },
        LeapRanged {
            buildup_duration,
            movement_duration,
            recover_duration,
            melee,
            projectile,
            ..
        } => {
            duration = secs(&[*buildup_duration, *movement_duration, *recover_duration]);
            let shot = projectile_hit(projectile, 0.0, 0.0);
            match melee {
                Some(m) => shot.merge(melee_hit(m, 0.0, 0.0)),
                None => shot,
            }
        },
        Shockwave {
            buildup_duration,
            swing_duration,
            recover_duration,
            damage,
            poise_damage,
            shockwave_speed,
            shockwave_duration,
            ..
        } => {
            duration = secs(&[*buildup_duration, *swing_duration, *recover_duration]);
            area_hit(*damage, *poise_damage, shockwave_speed * shockwave_duration)
        },
        LeapShockwave {
            buildup_duration,
            movement_duration,
            swing_duration,
            recover_duration,
            damage,
            poise_damage,
            shockwave_speed,
            shockwave_duration,
            ..
        } => {
            duration = secs(&[
                *buildup_duration,
                *movement_duration,
                *swing_duration,
                *recover_duration,
            ]);
            area_hit(*damage, *poise_damage, shockwave_speed * shockwave_duration)
        },
        LeapExplosionShockwave {
            buildup_duration,
            movement_duration,
            swing_duration,
            recover_duration,
            explosion_damage,
            explosion_poise,
            explosion_radius,
            shockwave_damage,
            shockwave_poise,
            shockwave_speed,
            shockwave_duration,
            ..
        } => {
            duration = secs(&[
                *buildup_duration,
                *movement_duration,
                *swing_duration,
                *recover_duration,
            ]);
            area_hit(*explosion_damage, *explosion_poise, *explosion_radius).merge(area_hit(
                *shockwave_damage,
                *shockwave_poise,
                shockwave_speed * shockwave_duration,
            ))
        },
        Explosion {
            buildup_duration,
            action_duration,
            recover_duration,
            damage,
            poise,
            radius,
            ..
        } => {
            duration = secs(&[*buildup_duration, *action_duration, *recover_duration]);
            area_hit(*damage, *poise, *radius)
        },
        BasicBeam {
            damage,
            range,
            energy_drain,
            ..
        } => {
            // Held: it lasts as long as the key is down, so no duration.
            drain = *energy_drain;
            Hit {
                damage: Some(StatRange::one(*damage)),
                poise: None,
                range: Some(StatRange::one(*range)),
            }
        },
        BasicAura {
            buildup_duration,
            cast_duration,
            recover_duration,
            range,
            ..
        }
        | StaticAura {
            buildup_duration,
            cast_duration,
            recover_duration,
            range,
            ..
        } => {
            duration = secs(&[*buildup_duration, *cast_duration, *recover_duration]);
            Hit {
                range: Some(StatRange::one(*range)),
                ..Hit::default()
            }
        },
        BasicSummon {
            buildup_duration,
            cast_duration,
            recover_duration,
            ..
        }
        | SelfBuff {
            buildup_duration,
            cast_duration,
            recover_duration,
            ..
        } => {
            duration = secs(&[*buildup_duration, *cast_duration, *recover_duration]);
            Hit::default()
        },
        SpriteSummon {
            buildup_duration,
            cast_duration,
            recover_duration,
            summon_distance,
            ..
        } => {
            duration = secs(&[*buildup_duration, *cast_duration, *recover_duration]);
            Hit {
                range: Some(StatRange::one(summon_distance.1)),
                ..Hit::default()
            }
        },
        Blink {
            buildup_duration,
            recover_duration,
            max_range,
            ..
        } => {
            duration = secs(&[*buildup_duration, *recover_duration]);
            Hit {
                range: Some(StatRange::one(*max_range)),
                ..Hit::default()
            }
        },
        Roll {
            buildup_duration,
            movement_duration,
            recover_duration,
            ..
        } => {
            duration = secs(&[*buildup_duration, *movement_duration, *recover_duration]);
            Hit::default()
        },
        Transform {
            buildup_duration,
            recover_duration,
            ..
        }
        | RegrowHead {
            buildup_duration,
            recover_duration,
            ..
        } => {
            duration = secs(&[*buildup_duration, *recover_duration]);
            Hit::default()
        },
        Boost {
            movement_duration, ..
        } => {
            duration = secs(&[*movement_duration]);
            Hit::default()
        },
        Music { play_duration, .. } => {
            duration = secs(&[*play_duration]);
            Hit::default()
        },
        Simple {
            buildup_duration, ..
        } => {
            duration = secs(&[*buildup_duration]);
            Hit::default()
        },
        // A block lasts while the key is held.
        BasicBlock { .. } | GlideBoost { .. } => Hit::default(),
    };

    // The beam's `energy_cost()` is only a 1/0 flag: its real cost is the drain.
    let energy = match ability {
        BasicBeam { .. } => 0.0,
        _ => ability.energy_cost(),
    };

    AbilityNumbers {
        energy: StatRange::one(energy).positive(),
        energy_per_second: StatRange::one(drain).positive(),
        damage: hit.damage.and_then(StatRange::positive),
        poise: hit.poise.and_then(StatRange::positive),
        range: hit.range.and_then(StatRange::positive),
        duration: duration.and_then(StatRange::positive),
    }
}

/// `12`, `12.5`, or `12-18` for a span; one decimal at most.
pub fn format_range(range: StatRange) -> String {
    fn num(v: f32) -> String {
        let tenths = (v * 10.0).round() / 10.0;
        if (tenths - tenths.round()).abs() < f32::EPSILON {
            format!("{:.0}", tenths)
        } else {
            format!("{:.1}", tenths)
        }
    }
    let (min, max) = (num(range.min), num(range.max));
    if min == max {
        min
    } else {
        // ASCII hyphen: the pixel font of the tooltips has no en dash.
        format!("{min}-{max}")
    }
}

/// One line per number, in a fixed order, ready to append to a tooltip.
pub fn numbers_text(numbers: &AbilityNumbers, loc: &Localization) -> String {
    [
        ("hud-ability-stats-energy", numbers.energy),
        (
            "hud-ability-stats-energy_per_second",
            numbers.energy_per_second,
        ),
        ("hud-ability-stats-damage", numbers.damage),
        ("hud-ability-stats-poise", numbers.poise),
        ("hud-ability-stats-range", numbers.range),
        ("hud-ability-stats-duration", numbers.duration),
    ]
    .into_iter()
    .filter_map(|(key, value)| {
        value.map(|v| {
            loc.get_msg_ctx(key, &fluent_args! { "value" => format_range(v) })
                .into_owned()
        })
    })
    .collect::<Vec<_>>()
    .join("\n")
}

/// The ability's title and description, with its numbers under the
/// description when the ability is known.
pub fn ability_description_with_stats<'a>(
    ability_id: &str,
    ability: Option<&CharacterAbility>,
    loc: &'a Localization,
) -> (Cow<'a, str>, Cow<'a, str>) {
    let (title, desc) = super::util::ability_description(ability_id, loc);
    let numbers = ability.map(ability_numbers).unwrap_or_default();
    if numbers.is_empty() {
        return (title, desc);
    }
    let text = numbers_text(&numbers, loc);
    let desc = if desc.is_empty() {
        Cow::Owned(text)
    } else {
        Cow::Owned(format!("{desc}\n\n{text}"))
    };
    (title, desc)
}

/// The ability in an auxiliary slot of the equipped weapon or glider, scaled
/// by the item stats and the skill tree like when it is used.
pub fn auxiliary_ability(
    ability: Ability,
    inventory: &Inventory,
    skill_set: &SkillSet,
    stance: Option<&Stance>,
    combo: Option<&Combo>,
    buffs: Option<&Buffs>,
) -> Option<CharacterAbility> {
    let (slot, index) = match ability {
        Ability::MainWeaponAux(i) => (EquipSlot::ActiveMainhand, i),
        Ability::OffWeaponAux(i) => (EquipSlot::ActiveOffhand, i),
        Ability::GliderAux(i) => (EquipSlot::Glider, i),
        Ability::ToolGuard
        | Ability::ToolPrimary
        | Ability::ToolSecondary
        | Ability::SpeciesMovement
        | Ability::Empty => return None,
    };
    let item = inventory.equipped(slot)?;
    let tool_kind = match &*item.kind() {
        ItemKind::Tool(tool) => Some(tool.kind),
        _ => None,
    };
    let config = item.item_config()?;
    let (found, _) = config.abilities.auxiliary(
        index,
        Some(skill_set),
        stance,
        Some(inventory),
        combo,
        buffs,
    )?;
    Some(
        found
            .ability
            .clone()
            .adjusted_by_skills(skill_set, tool_kind),
    )
}

/// The entry of `set` behind an icon of a weapon skill tree: the ability
/// named `ability_id` that `skill` unlocks, whether it is unlocked or not.
///
/// A contextual ability (a stance, dual wielding, a combo) gives the version
/// the current context would use, or else the last one, which is the one
/// without requirements.
fn skill_tree_entry<'a>(
    set: &'a AbilitySet<AbilityItem>,
    ability_id: &str,
    skill: Skill,
    inventory: &Inventory,
    stance: Option<&Stance>,
    combo: Option<&Combo>,
    buffs: Option<&Buffs>,
) -> Option<&'a AbilityItem> {
    set.guard
        .iter()
        .chain([&set.primary, &set.secondary])
        .chain(&set.abilities)
        .find_map(|kind| match kind {
            AbilityKind::Simple(_, item) => (item.id == ability_id).then_some(item),
            AbilityKind::Contextualized {
                pseudo_id,
                abilities,
            } => {
                if pseudo_id != ability_id && abilities.iter().all(|(_, (_, a))| a.id != ability_id)
                {
                    return None;
                }
                // Drop the skill requirement, so a locked ability still
                // picks the version of the current context.
                let unlocked = abilities
                    .iter()
                    .filter(|(_, (s, _))| *s == Some(skill))
                    .map(|(context, (_, a))| (*context, (None, a)))
                    .collect::<Vec<_>>();
                let fallback = unlocked.last().map(|(_, (_, a))| *a);
                AbilityKind::Contextualized {
                    pseudo_id: String::new(),
                    abilities: unlocked,
                }
                .ability(None, stance, Some(inventory), combo, buffs)
                .map(|(a, _)| *a)
                .or(fallback)
            },
        })
}

/// The ability behind an icon of a weapon skill tree, also while it is still
/// locked, with the skill tree applied like when it is used.
///
/// It comes from the equipped weapon of the tree's kind, scaled by its stats.
/// With no such weapon it is the base ability of the kind, and the bool is
/// true.
pub fn skill_tree_ability(
    skill: Skill,
    ability_id: &str,
    inventory: &Inventory,
    skill_set: &SkillSet,
    stance: Option<&Stance>,
    combo: Option<&Combo>,
    buffs: Option<&Buffs>,
) -> Option<(CharacterAbility, bool)> {
    let Some(SkillGroupKind::Weapon(tool_kind)) = skill.skill_group_kind() else {
        return None;
    };
    let entry = |set| skill_tree_entry(set, ability_id, skill, inventory, stance, combo, buffs);
    let equipped = [EquipSlot::ActiveMainhand, EquipSlot::ActiveOffhand]
        .into_iter()
        .filter_map(|slot| inventory.equipped(slot))
        .filter(|item| matches!(&*item.kind(), ItemKind::Tool(tool) if tool.kind == tool_kind))
        .find_map(|item| Some(entry(&item.item_config()?.abilities)?.ability.clone()));
    let (ability, base) = match equipped {
        Some(ability) => (ability, false),
        None => {
            let map = AbilityMap::load().read();
            let set = map.get_ability_set(&AbilitySpec::Tool(tool_kind))?;
            (entry(set)?.ability.clone(), true)
        },
    };
    Some((ability.adjusted_by_skills(skill_set, Some(tool_kind)), base))
}

/// The numbers of a skill tree icon, ready to append to its tooltip; headed
/// by a note when they are the base values because no weapon of the tree's
/// kind is equipped.
pub fn skill_tree_numbers_text(
    ability: Option<(CharacterAbility, bool)>,
    loc: &Localization,
) -> Option<String> {
    let (ability, base) = ability?;
    let numbers = ability_numbers(&ability);
    if numbers.is_empty() {
        return None;
    }
    let text = numbers_text(&numbers, loc);
    Some(if base {
        format!("{}\n{text}", loc.get_msg("hud-ability-stats-base"))
    } else {
        text
    })
}
