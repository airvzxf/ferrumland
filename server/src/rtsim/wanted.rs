//! Shows players which villagers are after them (#31). A loaded villager that
//! is hunting the player, or that sees them as an enemy and is close enough to
//! attack, marks them **Angry** when it knows of a theft of theirs, and
//! **Wanted** otherwise. Both can show at once. When Wanted runs out, the
//! grudges earned only by hitting people are forgotten; Angry calms nobody.

use super::{RtSim, sight::SIGHT_RANGE};
use crate::events::theft_fine::calm_forgiving_npcs;
use common::{
    comp::{
        Agent, Alignment, Buffs, Health, Mass, Player, Pos, Stats,
        buff::{Buff, BuffChange, BuffData, BuffKind, BuffSource, DestInfo},
    },
    event::{BuffEvent, EmitExt},
    event_emitters,
    resources::{Secs, Time},
    rtsim::ActorId,
    uid::Uid,
};
use common_ecs::{Job, Origin, Phase, System};
use hashbrown::HashMap;
use specs::{
    Entities, Entity, Join, LendJoin, Read, ReadStorage, SystemData, WriteExpect, WriteStorage,
    shred,
};

const CHECK_INTERVAL_SECS: f64 = 2.0;
/// How long a status lasts after the last check that found a hostile villager:
/// long enough that a check that lands while they pick a target again does not
/// make the status flicker.
const STATUS_SECS: f64 = 12.0;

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
    actor_ids: ReadStorage<'a, ActorId>,
    positions: ReadStorage<'a, Pos>,
    alignments: ReadStorage<'a, Alignment>,
    agents: WriteStorage<'a, Agent>,
    healths: WriteStorage<'a, Health>,
    uids: ReadStorage<'a, Uid>,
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
        // Bandits, cultists and monsters attack everyone: only villagers count.
        let npcs = (
            &data.actor_ids,
            &data.positions,
            &data.alignments,
            data.agents.maybe(),
            !&data.players,
        )
            .join()
            .filter(|(actor_id, _, alignment, ..)| {
                **alignment == Alignment::Npc && data.rtsim.is_npc(**actor_id)
            })
            .map(|(actor_id, pos, _, agent, _)| {
                let hostile_target = agent
                    .and_then(|agent| agent.target)
                    .filter(|target| target.hostile)
                    .map(|target| target.target);
                (*actor_id, pos.0, hostile_target)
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
            let (mut angry, mut wanted) = (false, false);
            for (npc, npc_pos, hostile_target) in &npcs {
                if angry && wanted {
                    break;
                }
                // Villagers also attack without any grudge, to defend themselves
                // or a neighbour, so a hunt counts whatever they feel. Enemies
                // are attacked within this range, even through walls.
                let hostile = *hostile_target == Some(entity)
                    || (npc_pos.distance_squared(pos.0) <= SIGHT_RANGE.powi(2)
                        && data.rtsim.npc_sees_enemy(*npc, *player));
                if !hostile {
                    continue;
                }
                if data.rtsim.npc_knows_theft(*npc, *player) {
                    angry = true;
                } else {
                    wanted = true;
                }
            }
            if wanted {
                this.wanted_until
                    .insert(*player, (entity, data.time.0 + STATUS_SECS));
            }
            for (kind, on) in [(BuffKind::Angry, angry), (BuffKind::Wanted, wanted)] {
                if !on {
                    continue;
                }
                // Restart the timer: the status ends STATUS_SECS after the last
                // hostile villager gave up on the player.
                emitters.emit(BuffEvent {
                    entity,
                    buff_change: BuffChange::RemoveByKind(kind),
                });
                emitters.emit(BuffEvent {
                    entity,
                    buff_change: BuffChange::Add(Buff::new(
                        kind,
                        BuffData::new(1.0, Some(Secs(STATUS_SECS))),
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
                    &mut data.healths,
                    &data.actor_ids,
                    entity,
                    player,
                    data.uids.get(entity).copied(),
                );
            }
        }
    }
}
