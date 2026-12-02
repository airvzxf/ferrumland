//! Marks players as wanted while a loaded NPC that can see them sees them as
//! an enemy, or holds a grudge and is chasing them (#31). When the status runs
//! out, the grudges earned only by hitting people are forgotten.

use super::{
    RtSim,
    sight::{can_see, eye_pos},
};
use crate::events::theft_fine::calm_forgiving_npcs;
use common::{
    comp::{
        Agent, Body, Buffs, Mass, Player, Pos, Scale, Stats,
        buff::{Buff, BuffChange, BuffData, BuffKind, BuffSource, DestInfo},
    },
    event::{BuffEvent, EmitExt},
    event_emitters,
    resources::{Secs, Time},
    rtsim::ActorId,
    terrain::TerrainGrid,
};
use common_ecs::{Job, Origin, Phase, System};
use hashbrown::HashMap;
use specs::{
    Entities, Entity, Join, LendJoin, Read, ReadExpect, ReadStorage, SystemData, WriteExpect,
    WriteStorage, shred,
};

const CHECK_INTERVAL_SECS: f64 = 2.0;
/// How long the wanted status lasts after the last check that found a hostile
/// NPC watching: long enough that losing sight for a moment, or a check that
/// lands between two hits, does not make the status flicker.
const WANTED_SECS: f64 = 12.0;

event_emitters! {
    struct Events[Emitters] {
        buff: BuffEvent,
    }
}

#[derive(Default)]
pub struct Sys {
    next_check: f64,
    /// The players marked wanted, and when their status runs out.
    wanted_until: HashMap<ActorId, (Entity, f64)>,
}

#[derive(SystemData)]
pub struct ReadData<'a> {
    entities: Entities<'a>,
    events: Events<'a>,
    time: Read<'a, Time>,
    rtsim: WriteExpect<'a, RtSim>,
    terrain: ReadExpect<'a, TerrainGrid>,
    actor_ids: ReadStorage<'a, ActorId>,
    positions: ReadStorage<'a, Pos>,
    bodies: ReadStorage<'a, Body>,
    scales: ReadStorage<'a, Scale>,
    agents: WriteStorage<'a, Agent>,
    players: ReadStorage<'a, Player>,
    buffs: ReadStorage<'a, Buffs>,
    stats: ReadStorage<'a, Stats>,
    masses: ReadStorage<'a, Mass>,
}

impl<'a> System<'a> for Sys {
    type SystemData = ReadData<'a>;

    const NAME: &'static str = "rtsim::wanted";
    const ORIGIN: Origin = Origin::Server;
    const PHASE: Phase = Phase::Create;

    fn run(job: &mut Job<Self>, mut data: Self::SystemData) {
        let this = &mut *job.own;
        if data.time.0 < this.next_check {
            return;
        }
        this.next_check = data.time.0 + CHECK_INTERVAL_SECS;

        let mut emitters = data.events.get_emitters();
        // Only loaded NPCs can see the player, and only they have a position.
        let npcs = (
            &data.actor_ids,
            &data.positions,
            data.bodies.maybe(),
            data.scales.maybe(),
            data.agents.maybe(),
            !&data.players,
        )
            .join()
            .filter(|(actor_id, ..)| data.rtsim.is_npc(**actor_id))
            .map(|(actor_id, pos, body, scale, agent, _)| {
                let hostile_target = agent
                    .and_then(|agent| agent.target)
                    .filter(|target| target.hostile)
                    .map(|target| target.target);
                (*actor_id, eye_pos(pos, body, scale), hostile_target)
            })
            .collect::<Vec<_>>();

        for (entity, player, pos, _, _) in (
            &data.entities,
            &data.actor_ids,
            &data.positions,
            &data.buffs,
            &data.players,
        )
            .join()
        {
            let player_eye = eye_pos(pos, data.bodies.get(entity), data.scales.get(entity));
            let hated = npcs.iter().any(|(npc, npc_eye, hostile_target)| {
                // A single hit leaves a grudge too weak for `NEGATIVE`, yet the
                // NPC already chases the player: any grudge is enough then.
                let hostile = data.rtsim.npc_sees_enemy(*npc, *player)
                    || (*hostile_target == Some(entity)
                        && data.rtsim.npc_holds_grudge(*npc, *player));
                hostile && can_see(&data.terrain, *npc_eye, player_eye)
            });
            if hated {
                this.wanted_until
                    .insert(*player, (entity, data.time.0 + WANTED_SECS));
                // Restart the timer: the status ends WANTED_SECS after the last
                // hostile NPC lost sight of the player.
                emitters.emit(BuffEvent {
                    entity,
                    buff_change: BuffChange::RemoveByKind(BuffKind::Wanted),
                });
                emitters.emit(BuffEvent {
                    entity,
                    buff_change: BuffChange::Add(Buff::new(
                        BuffKind::Wanted,
                        BuffData::new(1.0, Some(Secs(WANTED_SECS))),
                        Vec::new(),
                        BuffSource::World,
                        *data.time,
                        DestInfo {
                            stats: data.stats.get(entity),
                            mass: data.masses.get(entity),
                        },
                        None,
                        None,
                    )),
                });
            }
        }

        let now = data.time.0;
        let expired = this
            .wanted_until
            .extract_if(|_, (_, until)| *until <= now)
            .collect::<Vec<_>>();
        for (player, (entity, _)) in expired {
            data.rtsim.hook_forgive_hits(player);
            if data.entities.is_alive(entity) {
                calm_forgiving_npcs(
                    &data.rtsim,
                    &mut data.agents,
                    &data.actor_ids,
                    entity,
                    player,
                );
            }
        }
    }
}
