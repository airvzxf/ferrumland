//! Shows players where they stand with the villagers (#31), and which of them
//! are after the player (#51).
//!
//! **Angry** lasts for as long as some villager remembers a theft of theirs,
//! and lights up while one who does is hunting them, or sees them as an enemy
//! and is close enough to attack. **Wanted** means that a villager who knows of
//! no theft is doing so. Both can show at once. When Wanted runs out, the
//! grudges earned only by hitting people are forgotten; Angry calms nobody.

use super::{RtSim, sight::SIGHT_RANGE};
use crate::client::Client;
use common::{
    comp::{
        Agent, Alignment, Buffs, Health, Mass, Player, Pos, Stats,
        buff::{ANGRY_CALM, ANGRY_LIT, Buff, BuffChange, BuffData, BuffKind, BuffSource, DestInfo},
    },
    event::{BuffEvent, EmitExt},
    event_emitters,
    resources::{Secs, Time},
    rtsim::{ActorId, NpcAction},
    shared_server_config::ServerConstants,
    uid::Uid,
};
use common_ecs::{Job, Origin, Phase, System};
use common_net::msg::ServerGeneral;
use hashbrown::HashMap;
use specs::{
    Entities, Entity, Join, LendJoin, Read, ReadExpect, ReadStorage, SystemData, WriteExpect,
    WriteStorage, shred,
};

const CHECK_INTERVAL_SECS: f64 = 2.0;
/// How far the countdown of Angry may drift from the theft's before it is
/// corrected.
const ANGRY_DRIFT_SECS: f64 = 5.0;
/// How long Wanted lasts, and Angry stays lit, after the last check that found
/// a hostile villager: long enough that a check that lands while they pick a
/// target again does not make the status flicker.
const STATUS_SECS: f64 = 12.0;

event_emitters! {
    struct Events[Emitters] {
        buff: BuffEvent,
    }
}

/// Stops the rtsim NPCs that no longer hold a grudge against a forgiven thief
/// from chasing them: drops the thief as their hostile target and the queued
/// orders to attack them, so they do not pick the fight up again later.
///
/// Agents also defend themselves and their friends from whoever last hurt
/// them, for as long as that stays their last health change. An NPC only heals
/// with food or potions, so one without them would attack the thief again the
/// next time it sees them: a forgiving NPC forgets that the thief hurt it.
pub(crate) fn calm_forgiving_npcs(
    rtsim: &RtSim,
    agents: &mut WriteStorage<Agent>,
    healths: &mut WriteStorage<Health>,
    rtsim_actors: &ReadStorage<ActorId>,
    thief_entity: Entity,
    thief: ActorId,
    thief_uid: Option<Uid>,
) {
    let mut npcs = (agents, rtsim_actors, healths.maybe()).lend_join();
    while let Some((agent, npc, health)) = npcs.next() {
        if rtsim.npc_feels(*npc, thief, rtsim::data::Sentiment::NEGATIVE) {
            continue;
        }
        if let Some(mut health) = health
            && thief_uid.is_some_and(|uid| {
                health
                    .last_change
                    .damage_by()
                    .is_some_and(|by| by.uid() == uid)
            })
        {
            health.last_change.by = None;
        }
        if agent
            .target
            .is_some_and(|target| target.hostile && target.target == thief_entity)
        {
            agent.target = None;
        }
        agent
            .rtsim_controller
            .actions
            .retain(|action| !matches!(action, NpcAction::Attack(t) if *t == thief));
    }
}

#[derive(Default)]
pub struct Sys {
    next_check: f64,
    /// When the Angry status of each player stops being lit.
    lit_until: HashMap<ActorId, f64>,
    /// The players marked wanted, and when their status runs out.
    wanted_until: HashMap<ActorId, (Entity, f64)>,
    /// The villagers each player was last told are after them.
    last_sent: HashMap<Entity, Vec<Uid>>,
}

#[derive(SystemData)]
pub struct ReadData<'a> {
    entities: Entities<'a>,
    events: Events<'a>,
    time: Read<'a, Time>,
    server_constants: ReadExpect<'a, ServerConstants>,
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
    clients: ReadStorage<'a, Client>,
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

        let now = data.time.0;
        this.lit_until.retain(|_, until| *until > now);
        this.last_sent
            .retain(|entity, _| data.entities.is_alive(*entity) && data.clients.contains(*entity));

        let mut emitters = data.events.get_emitters();
        // Bandits, cultists and monsters attack everyone: only villagers count.
        let npcs = (
            &data.actor_ids,
            &data.uids,
            &data.positions,
            &data.alignments,
            data.agents.maybe(),
            !&data.players,
        )
            .join()
            .filter(|(actor_id, _, _, alignment, ..)| {
                **alignment == Alignment::Npc && data.rtsim.is_npc(**actor_id)
            })
            .map(|(actor_id, uid, pos, _, agent, _)| {
                let hostile_target = agent
                    .and_then(|agent| agent.target)
                    .filter(|target| target.hostile)
                    .map(|target| target.target);
                (*actor_id, *uid, pos.0, hostile_target)
            })
            .collect::<Vec<_>>();

        for (entity, player, pos, buffs, _) in (
            &data.entities,
            &data.actor_ids,
            &data.positions,
            &data.buffs,
            &data.players,
        )
            .join()
        {
            let (mut angry, mut wanted) = (false, false);
            let mut pursuers = Vec::new();
            for (npc, uid, npc_pos, hostile_target) in &npcs {
                // Villagers also attack without any grudge, to defend themselves
                // or a neighbour, so a hunt counts whatever they feel. Enemies
                // are attacked within this range, even through walls.
                let hostile = *hostile_target == Some(entity)
                    || (npc_pos.distance_squared(pos.0) <= SIGHT_RANGE.powi(2)
                        && data.rtsim.npc_sees_enemy(*npc, *player));
                if !hostile {
                    continue;
                }
                pursuers.push(*uid);
                if data.rtsim.npc_knows_theft(*npc, *player) {
                    angry = true;
                } else {
                    wanted = true;
                }
            }
            if let Some(client) = data.clients.get(entity)
                && this.last_sent.get(&entity) != Some(&pursuers)
            {
                client.send_fallible(ServerGeneral::Pursuers(pursuers.clone()));
                this.last_sent.insert(entity, pursuers);
            }
            let mut set_buff = |kind, strength, secs: Option<f64>| {
                emitters.emit(BuffEvent {
                    entity,
                    buff_change: BuffChange::RemoveByKind(kind),
                });
                if let Some(secs) = secs {
                    emitters.emit(BuffEvent {
                        entity,
                        buff_change: BuffChange::Add(Buff::new(
                            kind,
                            BuffData::new(strength, Some(Secs(secs))),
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
            };

            if wanted {
                this.wanted_until
                    .insert(*player, (entity, now + STATUS_SECS));
                // Restart the timer: the status ends STATUS_SECS after the last
                // hostile villager gave up on the player.
                set_buff(BuffKind::Wanted, 1.0, Some(STATUS_SECS));
            }

            if angry {
                this.lit_until.insert(*player, now + STATUS_SECS);
            }
            let strength = if this.lit_until.contains_key(player) {
                ANGRY_LIT
            } else {
                ANGRY_CALM
            };
            let secs = data
                .rtsim
                .latest_known_theft(*player)
                .map(|(remaining, _)| remaining / data.server_constants.day_cycle_coefficient)
                .filter(|secs| *secs > 0.0);
            let current = buffs
                .iter_kind(BuffKind::Angry)
                .next()
                .map(|(_, buff)| (buff.data.strength, buff.end_time.map_or(0.0, |end| end.0)));
            let up_to_date = match (current, secs) {
                (Some((shown, end)), Some(secs)) => {
                    shown == strength && (end - now - secs).abs() < ANGRY_DRIFT_SECS
                },
                (current, secs) => current.is_none() && secs.is_none(),
            };
            if !up_to_date {
                set_buff(BuffKind::Angry, strength, secs);
            }
        }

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
