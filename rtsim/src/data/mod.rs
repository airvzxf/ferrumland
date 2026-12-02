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
    /// Settles `thief`'s thefts at `site` (#31): the people who live there no
    /// longer dislike them, and the thefts nobody has heard of yet are
    /// forgotten.
    pub fn forgive_thief(&mut self, thief: ActorId, site: Option<SiteId>) {
        if site.is_some() {
            for actor in self.actors.values_mut() {
                if actor.home == site
                    && let Some(npc) = actor.npc_mut()
                {
                    npc.sentiments
                        .toward_mut(thief)
                        .limit_below(Sentiment::NEGATIVE);
                }
            }
        }
        self.reports.reports.retain(|_, report| {
            !matches!(
                report.kind,
                ReportKind::Theft { thief: t, site: s, .. } if t == thief && s == site
            )
        });
    }

    /// Calms the grudges `actor` earned by hitting people (#31), once they are
    /// no longer wanted: everyone who does not know of a theft of theirs goes
    /// back to neutral. Grudges over thefts stay until the thief dies.
    pub fn forgive_hits(&mut self, actor: ActorId) {
        forgive_hits(&mut self.actors, &self.reports, actor);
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

/// See [`Data::forgive_hits`].
fn forgive_hits(actors: &mut Actors, reports: &Reports, actor: ActorId) {
    for npc in actors.values_mut().filter_map(|a| a.npc_mut()) {
        if !npc.sentiments.toward(actor).holds_grudge() {
            continue;
        }
        if !knows_theft(npc, reports, actor) {
            npc.sentiments.toward_mut(actor).forget_grudge();
        }
    }
}

fn knows_theft(npc: &actor::Npc, reports: &Reports, thief: ActorId) -> bool {
    npc.known_reports.iter().any(|id| {
        matches!(
            reports.get(*id).map(|report| &report.kind),
            Some(ReportKind::Theft { thief: t, .. }) if *t == thief
        )
    })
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
            .change_by(-0.32, Sentiment::ENEMY - 0.05);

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
}
