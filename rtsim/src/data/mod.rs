pub mod actor;
pub mod airship;
pub mod architect;
pub mod faction;
pub mod nature;
pub mod quest;
pub mod report;
pub mod sentiment;
pub mod site;

pub use self::{
    actor::{Actor, Actors},
    faction::{Faction, FactionId, Factions},
    nature::Nature,
    quest::Quests,
    report::{Report, ReportId, ReportKind, Reports},
    sentiment::{Sentiment, Sentiments},
    site::{Site, SiteId, Sites},
};
use airship::AirshipSim;
use architect::Architect;
use common::{resources::TimeOfDay, rtsim::ActorId};
use enum_map::{Enum, EnumMap, enum_map};
use serde::{Deserialize, Serialize, de, ser};
use std::{
    cmp::PartialEq,
    fmt,
    io::{Read, Write},
    marker::PhantomData,
};

/// The current version of rtsim data.
///
/// Note that this number does *not* need incrementing on every change: most
/// field removals/additions are fine. This number should only be incremented
/// when we wish to perform a *hard purge* of rtsim data.
pub const CURRENT_VERSION: u32 = 11;

#[derive(Clone, Serialize, Deserialize)]
pub struct Data {
    // Absence of field just implied version = 0
    #[serde(default)]
    pub version: u32,

    pub nature: Nature,
    #[serde(default)]
    pub actors: Actors,
    #[serde(default)]
    pub sites: Sites,
    #[serde(default)]
    pub factions: Factions,
    #[serde(default)]
    pub reports: Reports,
    #[serde(default)]
    pub architect: Architect,
    #[serde(default)]
    pub quests: Quests,

    #[serde(default)]
    pub tick: u64,
    #[serde(default)]
    pub time_of_day: TimeOfDay,

    // If true, rtsim data will be ignored (and, hence, overwritten on next save) on load.
    #[serde(default)]
    pub should_purge: bool,

    #[serde(skip)]
    pub airship_sim: AirshipSim,
}

pub enum ReadError {
    Load(rmp_serde::decode::Error),
    // Preserve old data
    VersionMismatch(Box<Data>),
}

impl fmt::Debug for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Load(err) => err.fmt(f),
            Self::VersionMismatch(_) => write!(f, "VersionMismatch"),
        }
    }
}

pub type WriteError = rmp_serde::encode::Error;

impl Data {
    /// Dying settles everything `actor` did to people (#31): nobody holds a
    /// grudge against them any more, their thefts are forgotten, and their
    /// killings are mourned as plain deaths, so nobody who hears of them later
    /// takes against them (#159).
    pub fn forgive_all(&mut self, actor: ActorId) {
        forgive_all(&mut self.actors, &mut self.reports, actor);
    }

    /// Calms the grudges `actor` earned by hitting people (#31), once they are
    /// no longer wanted: everyone who does not know of a theft of theirs goes
    /// back to neutral. Grudges over thefts last until the theft is forgotten,
    /// and those over killings fade with time (#159).
    pub fn forgive_hits(&mut self, actor: ActorId) {
        forgive_hits(&mut self.actors, &self.reports, actor);
    }

    /// The latest theft by `thief` that some NPC knows of (#31).
    pub fn latest_known_theft(&self, thief: ActorId) -> Option<&Report> {
        latest_known_theft(&self.actors, &self.reports, thief)
    }

    /// Forgets the reports that are too old, along with the grudges over the
    /// thefts among them (#31).
    pub fn cleanup_reports(&mut self) {
        forget_old_thefts(&mut self.actors, &self.reports, self.time_of_day);
        self.reports.cleanup(self.time_of_day);
    }

    /// Whether the NPC `npc` knows of a theft by `thief` (#31).
    pub fn npc_knows_theft(&self, npc: ActorId, thief: ActorId) -> bool {
        self.actors
            .get(npc)
            .and_then(|actor| actor.npc())
            .is_some_and(|npc| knows_theft(npc, &self.reports, thief))
    }

    pub fn spawn_actor(&mut self, actor: Actor) -> ActorId {
        let home = actor.home;
        let id = self.actors.create_actor(actor);
        if let Some(home) = home.and_then(|home| self.sites.get_mut(home)) {
            home.population.insert(id);
        }
        id
    }

    pub fn from_reader<R: Read>(reader: R) -> Result<Box<Self>, ReadError> {
        rmp_serde::decode::from_read(reader)
            .map_err(ReadError::Load)
            .and_then(|data: Data| {
                if data.version == CURRENT_VERSION {
                    Ok(Box::new(data))
                } else {
                    Err(ReadError::VersionMismatch(Box::new(data)))
                }
            })
    }

    pub fn write_to<W: Write>(&self, mut writer: W) -> Result<(), WriteError> {
        rmp_serde::encode::write_named(&mut writer, self)
    }

    /// Perform whatever initial preparation is required for rtsim data to be
    /// ready for simulation.
    ///
    /// This might include populating caches, normalising data, etc.
    pub fn prepare(&mut self) { self.quests.prepare(); }
}

fn rugged_ser_enum_map<
    K: Enum + Serialize,
    V: From<i16> + PartialEq + Serialize,
    S: ser::Serializer,
    const DEFAULT: i16,
>(
    map: &EnumMap<K, V>,
    ser: S,
) -> Result<S::Ok, S::Error> {
    ser.collect_map(map.iter().filter(|(_, v)| v != &&V::from(DEFAULT)))
}

fn rugged_de_enum_map<
    'a,
    K: Enum + Deserialize<'a>,
    V: From<i16> + Deserialize<'a>,
    D: de::Deserializer<'a>,
    const DEFAULT: i16,
>(
    de: D,
) -> Result<EnumMap<K, V>, D::Error> {
    struct Visitor<K, V, const DEFAULT: i16>(PhantomData<(K, V)>);

    impl<'de, K, V, const DEFAULT: i16> de::Visitor<'de> for Visitor<K, V, DEFAULT>
    where
        K: Enum + Deserialize<'de>,
        V: From<i16> + Deserialize<'de>,
    {
        type Value = EnumMap<K, V>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            write!(formatter, "a map")
        }

        fn visit_map<M: de::MapAccess<'de>>(self, mut access: M) -> Result<Self::Value, M::Error> {
            let mut entries = EnumMap::default();
            while let Some((key, value)) = access.next_entry()? {
                entries[key] = Some(value);
            }
            Ok(enum_map! { key => entries[key].take().unwrap_or_else(|| V::from(DEFAULT)) })
        }
    }

    de.deserialize_map(Visitor::<_, _, DEFAULT>(PhantomData))
}

/// See [`Data::forgive_all`].
fn forgive_all(actors: &mut Actors, reports: &mut Reports, actor: ActorId) {
    for npc in actors.values_mut().filter_map(|a| a.npc_mut()) {
        if npc.sentiments.toward(actor).holds_grudge() {
            npc.sentiments.toward_mut(actor).forget_grudge();
        }
    }
    reports
        .reports
        .retain(|_, report| report.thief() != Some(actor));
    for report in reports.reports.values_mut() {
        if let ReportKind::Death { killer, .. } = &mut report.kind
            && *killer == Some(actor)
        {
            *killer = None;
        }
    }
}

/// See [`Data::forgive_hits`].
fn forgive_hits(actors: &mut Actors, reports: &Reports, actor: ActorId) {
    for npc in actors.values_mut().filter_map(|a| a.npc_mut()) {
        let sentiment = npc.sentiments.toward(actor);
        // Hits alone never make an enemy, so without a theft this is a killing.
        if sentiment.holds_grudge()
            && !sentiment.is(Sentiment::ENEMY)
            && !knows_theft(npc, reports, actor)
        {
            npc.sentiments.toward_mut(actor).forget_grudge();
        }
    }
}

fn knows_theft(npc: &actor::Npc, reports: &Reports, thief: ActorId) -> bool {
    npc.known_reports.iter().any(|id| {
        reports
            .get(*id)
            .is_some_and(|report| report.thief() == Some(thief))
    })
}

/// See [`Data::latest_known_theft`].
fn latest_known_theft<'a>(
    actors: &Actors,
    reports: &'a Reports,
    thief: ActorId,
) -> Option<&'a Report> {
    let mut thefts = reports
        .iter()
        .filter(|(_, report)| report.thief() == Some(thief))
        .collect::<Vec<_>>();
    thefts.sort_by(|(_, a), (_, b)| b.at_tod.0.total_cmp(&a.at_tod.0));
    thefts
        .into_iter()
        .find(|(id, _)| {
            actors
                .values()
                .filter_map(|actor| actor.npc())
                .any(|npc| npc.known_reports.contains(id))
        })
        .map(|(_, report)| report)
}

/// Drops the grudges over thefts that are about to be forgotten, from the NPCs
/// that know of no later theft by the same thief. Grudges over killings stay,
/// to fade with time (#159).
fn forget_old_thefts(actors: &mut Actors, reports: &Reports, now: TimeOfDay) {
    let old = reports
        .iter()
        .filter(|(_, report)| report.remaining(now) <= 0.0)
        .filter_map(|(id, report)| Some((id, report.thief()?)))
        .collect::<Vec<_>>();
    if old.is_empty() {
        return;
    }
    for npc in actors.values_mut().filter_map(|a| a.npc_mut()) {
        for (id, thief) in &old {
            if npc.known_reports.remove(id)
                && !knows_theft(npc, reports, *thief)
                // Thefts and hits stop at this cap: anything worse is a killing.
                && !npc.sentiments.toward(*thief).is(Sentiment::THEFT_CAP)
            {
                npc.sentiments.toward_mut(*thief).forget_grudge();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{
        character::CharacterId,
        comp::{Body, humanoid},
        rtsim::Role,
        terrain::SpriteKind,
    };
    use vek::Vec3;

    fn human() -> Body { Body::Humanoid(humanoid::Body::random()) }

    /// When the wanted status runs out (#31), a grudge over hits is forgotten,
    /// and a grudge from a known theft stays.
    #[test]
    fn forgiving_hits_keeps_theft_grudges() {
        let mut actors = Actors::default();
        let mut reports = Reports::default();
        let player = actors.create_actor(Actor::new_character(
            CharacterId(1),
            1,
            Vec3::zero(),
            human(),
            actor::SimulationMode::Loaded,
        ));
        let mut npc = |seed| {
            actors.create_actor(Actor::new_npc(
                seed,
                Vec3::zero(),
                human(),
                Role::Civilised(None),
            ))
        };
        let (hit, robbed) = (npc(2), npc(3));
        let theft = reports.create(Report {
            kind: ReportKind::Theft {
                thief: player,
                site: None,
                sprite: SpriteKind::Apple,
            },
            at_tod: TimeOfDay(0.0),
        });
        for id in [hit, robbed] {
            let npc = actors.get_mut(id).and_then(|a| a.npc_mut()).unwrap();
            npc.sentiments
                .toward_mut(player)
                .change_by(-0.1, Sentiment::ENEMY);
        }
        let robbed_npc = actors.get_mut(robbed).and_then(|a| a.npc_mut()).unwrap();
        robbed_npc.known_reports.insert(theft);
        robbed_npc
            .sentiments
            .toward_mut(player)
            .change_by(-0.32, Sentiment::THEFT_CAP);

        // Only the robbed NPC makes the player Angry; the other one, Wanted.
        let knows = |id| {
            knows_theft(
                actors.get(id).and_then(|a| a.npc()).unwrap(),
                &reports,
                player,
            )
        };
        assert!(!knows(hit));
        assert!(knows(robbed));

        forgive_hits(&mut actors, &reports, player);

        let feels = |id| {
            actors
                .get(id)
                .and_then(|a| a.npc())
                .unwrap()
                .sentiments
                .toward(player)
                .holds_grudge()
        };
        assert!(!feels(hit));
        assert!(feels(robbed));
    }
    /// Time does not wear down the grudges over known thefts (#31); it does
    /// wear down the ones over hits, and over killings by a player as upstream
    /// does (#159), or by anyone else. A killing by a known thief fades down to
    /// what thefts reach.
    #[test]
    fn only_known_thefts_hold_against_time() {
        let mut actors = Actors::default();
        let mut reports = Reports::default();
        let player = actors.create_actor(Actor::new_character(
            CharacterId(1),
            1,
            Vec3::zero(),
            human(),
            actor::SimulationMode::Loaded,
        ));
        let mut npc = || {
            actors.create_actor(Actor::new_npc(
                2,
                Vec3::zero(),
                human(),
                Role::Civilised(None),
            ))
        };
        let (robbed, robbed_and_bereaved, bereaved, hit, other) =
            (npc(), npc(), npc(), npc(), npc());
        let theft = reports.create(Report {
            kind: ReportKind::Theft {
                thief: player,
                site: None,
                sprite: SpriteKind::Apple,
            },
            at_tod: TimeOfDay(0.0),
        });
        let mut feel = |id, target: ActorId, change, cap| {
            let npc = actors.get_mut(id).and_then(|a| a.npc_mut()).unwrap();
            npc.sentiments.toward_mut(target).change_by(change, cap);
        };
        feel(robbed, player, -0.32, Sentiment::THEFT_CAP);
        feel(robbed_and_bereaved, player, -0.75, Sentiment::VILLAIN);
        feel(bereaved, player, -0.75, Sentiment::VILLAIN);
        feel(bereaved, other, -0.75, Sentiment::VILLAIN);
        feel(hit, player, -0.1, Sentiment::ENEMY);
        for id in [robbed, robbed_and_bereaved] {
            let npc = actors.get_mut(id).and_then(|a| a.npc_mut()).unwrap();
            npc.known_reports.insert(theft);
        }

        // Far longer than any of these grudges takes to fade.
        for _ in 0..100_000 {
            for npc in actors.values_mut().filter_map(|a| a.npc_mut()) {
                npc.decay_sentiments(&reports, &mut rand::rng(), 1.0);
            }
        }

        let feels = |id, target: ActorId| {
            *actors
                .get(id)
                .and_then(|a| a.npc())
                .unwrap()
                .sentiments
                .toward(target)
        };
        assert!(feels(robbed, player).is(Sentiment::RIVAL));
        let thief_and_killer = feels(robbed_and_bereaved, player);
        assert!(
            thief_and_killer.is(Sentiment::ENEMY) && !thief_and_killer.is(Sentiment::THEFT_CAP)
        );
        assert!(!feels(bereaved, player).holds_grudge());
        assert!(!feels(bereaved, other).holds_grudge());
        assert!(!feels(hit, player).holds_grudge());
    }

    /// A grudge over a theft ends when the theft is forgotten, 1.5 days later
    /// (#31), unless the NPC also saw a killing: hits do not settle that one,
    /// which fades with time instead (#159).
    #[test]
    fn forgotten_thefts_end_grudges_but_killings_stay() {
        const DAY: f64 = 60.0 * 60.0 * 24.0;
        let mut actors = Actors::default();
        let mut reports = Reports::default();
        let player = actors.create_actor(Actor::new_character(
            CharacterId(1),
            1,
            Vec3::zero(),
            human(),
            actor::SimulationMode::Loaded,
        ));
        let mut theft = |at_tod| {
            reports.create(Report {
                kind: ReportKind::Theft {
                    thief: player,
                    site: None,
                    sprite: SpriteKind::Apple,
                },
                at_tod: TimeOfDay(at_tod),
            })
        };
        // The last theft is the newest, but nobody saw it.
        let (old, new, _unseen) = (theft(0.0), theft(DAY), theft(2.0 * DAY));
        let mut npc = |seed, known: &[ReportId], killing: bool| {
            let id = actors.create_actor(Actor::new_npc(
                seed,
                Vec3::zero(),
                human(),
                Role::Civilised(None),
            ));
            let npc = actors.get_mut(id).and_then(|a| a.npc_mut()).unwrap();
            npc.known_reports.extend(known.iter().copied());
            let sentiment = npc.sentiments.toward_mut(player);
            for _ in 0..2 * known.len() {
                sentiment.change_by(-0.32, Sentiment::THEFT_CAP);
            }
            if killing {
                sentiment.change_by(-0.75, Sentiment::VILLAIN);
            }
            id
        };
        let robbed_once = npc(2, &[old], false);
        let robbed_again = npc(3, &[old, new], false);
        let robbed_and_bereaved = npc(4, &[old], true);
        let bereaved = npc(5, &[], true);

        let latest = latest_known_theft(&actors, &reports, player).unwrap();
        assert_eq!(latest.at_tod.0, DAY);
        assert_eq!(latest.remaining(TimeOfDay(2.0 * DAY)), 0.5 * DAY);

        forget_old_thefts(&mut actors, &reports, TimeOfDay(1.6 * DAY));
        forgive_hits(&mut actors, &reports, player);

        let enemy = |id| {
            actors
                .get(id)
                .and_then(|a| a.npc())
                .unwrap()
                .sentiments
                .toward(player)
                .is(Sentiment::ENEMY)
        };
        assert!(!enemy(robbed_once));
        assert!(enemy(robbed_again));
        assert!(enemy(robbed_and_bereaved));
        assert!(enemy(bereaved));
    }

    /// When the killer dies (#159), their thefts are forgotten and the killing
    /// stays as a death to mourn, with no killer: whoever hears of it later
    /// takes against nobody, since `check_inbox` only blames a known killer.
    #[test]
    fn dying_settles_killings() {
        let mut actors = Actors::default();
        let mut reports = Reports::default();
        let player = actors.create_actor(Actor::new_character(
            CharacterId(1),
            1,
            Vec3::zero(),
            human(),
            actor::SimulationMode::Loaded,
        ));
        let mut npc = |seed| {
            actors.create_actor(Actor::new_npc(
                seed,
                Vec3::zero(),
                human(),
                Role::Civilised(None),
            ))
        };
        let (victim, bereaved, other_victim) = (npc(2), npc(3), npc(4));
        let mut death = |actor, killer| {
            reports.create(Report {
                kind: ReportKind::Death { actor, killer },
                at_tod: TimeOfDay(0.0),
            })
        };
        let murder = death(victim, Some(player));
        let murder_by_npc = death(other_victim, Some(bereaved));
        let theft = reports.create(Report {
            kind: ReportKind::Theft {
                thief: player,
                site: None,
                sprite: SpriteKind::Apple,
            },
            at_tod: TimeOfDay(0.0),
        });
        let npc = actors.get_mut(bereaved).and_then(|a| a.npc_mut()).unwrap();
        npc.known_reports.extend([murder, theft]);
        npc.sentiments
            .toward_mut(player)
            .change_by(-0.75, Sentiment::VILLAIN);

        forgive_all(&mut actors, &mut reports, player);

        assert!(reports.get(theft).is_none());
        let killer = |id| match reports.get(id).map(|report| &report.kind) {
            Some(ReportKind::Death { killer, .. }) => *killer,
            _ => panic!("the death is still mourned"),
        };
        assert_eq!(killer(murder), None);
        // Other killers are still blamed.
        assert_eq!(killer(murder_by_npc), Some(bereaved));
        let npc = actors.get(bereaved).and_then(|a| a.npc()).unwrap();
        assert!(!npc.sentiments.toward(player).holds_grudge());
    }
}
