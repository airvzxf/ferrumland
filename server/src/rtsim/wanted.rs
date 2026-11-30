//! Marks players as wanted while a loaded NPC near them sees them as an enemy
//! (#31).

use super::RtSim;
use common::{
    comp::{
        Buffs, Mass, Player, Pos, Stats,
        buff::{Buff, BuffChange, BuffData, BuffKind, BuffSource, DestInfo},
    },
    event::{BuffEvent, EmitExt},
    event_emitters,
    resources::Time,
    rtsim::ActorId,
};
use common_ecs::{Job, Origin, Phase, System};
use specs::{Entities, Join, Read, ReadExpect, ReadStorage};

const CHECK_INTERVAL_SECS: f64 = 2.0;
/// How close an NPC that hates the player must be for the player to be wanted.
const WANTED_RANGE: f32 = 24.0;

event_emitters! {
    struct Events[Emitters] {
        buff: BuffEvent,
    }
}

#[derive(Default)]
pub struct Sys {
    next_check: f64,
}

impl<'a> System<'a> for Sys {
    type SystemData = (
        Entities<'a>,
        Events<'a>,
        Read<'a, Time>,
        ReadExpect<'a, RtSim>,
        ReadStorage<'a, ActorId>,
        ReadStorage<'a, Pos>,
        ReadStorage<'a, Player>,
        ReadStorage<'a, Buffs>,
        ReadStorage<'a, Stats>,
        ReadStorage<'a, Mass>,
    );

    const NAME: &'static str = "rtsim::wanted";
    const ORIGIN: Origin = Origin::Server;
    const PHASE: Phase = Phase::Create;

    fn run(
        job: &mut Job<Self>,
        (entities, events, time, rtsim, actor_ids, positions, players, buffs, stats, masses): Self::SystemData,
    ) {
        let this = &mut *job.own;
        if time.0 < this.next_check {
            return;
        }
        this.next_check = time.0 + CHECK_INTERVAL_SECS;

        let mut emitters = events.get_emitters();
        // Only loaded NPCs can see the player, and only they have a position.
        let npcs = (&actor_ids, &positions, !&players)
            .join()
            .filter(|(actor_id, _, _)| rtsim.is_npc(**actor_id))
            .map(|(actor_id, pos, _)| (*actor_id, pos.0))
            .collect::<Vec<_>>();

        for (entity, player, pos, buffs, _) in
            (&entities, &actor_ids, &positions, &buffs, &players).join()
        {
            let hated = npcs.iter().any(|(npc, npc_pos)| {
                npc_pos.distance_squared(pos.0) <= WANTED_RANGE.powi(2)
                    && rtsim.npc_sees_enemy(*npc, *player)
            });
            let wanted = buffs.contains(BuffKind::Wanted);
            if hated && !wanted {
                emitters.emit(BuffEvent {
                    entity,
                    buff_change: BuffChange::Add(Buff::new(
                        BuffKind::Wanted,
                        BuffData::new(1.0, None),
                        Vec::new(),
                        BuffSource::World,
                        *time,
                        DestInfo {
                            stats: stats.get(entity),
                            mass: masses.get(entity),
                        },
                        None,
                        None,
                    )),
                });
            } else if !hated && wanted {
                emitters.emit(BuffEvent {
                    entity,
                    buff_change: BuffChange::RemoveByKind(BuffKind::Wanted),
                });
            }
        }
    }
}
