//! Sends each player the NPCs near them that would offer a quest (#9).

use super::RtSim;
use crate::client::Client;
use common::{
    comp::{Inventory, Pos, Stats},
    map::Marker,
    resources::Time,
    rtsim::{ActorId, ItemResource},
};
use common_ecs::{Job, Origin, Phase, System};
use common_net::msg::ServerGeneral;
use hashbrown::HashMap;
use rtsim::quest_givers::{in_range, marker, offers_quests};
use specs::{Entities, Entity as EcsEntity, Join, Read, ReadExpect, ReadStorage};

const SYNC_INTERVAL_SECS: f64 = 3.0;

#[derive(Default)]
pub struct Sys {
    last_sent: HashMap<EcsEntity, Vec<Marker>>,
    next_sync: f64,
}

impl<'a> System<'a> for Sys {
    type SystemData = (
        Entities<'a>,
        Read<'a, Time>,
        ReadExpect<'a, RtSim>,
        ReadStorage<'a, ActorId>,
        ReadStorage<'a, Pos>,
        ReadStorage<'a, Stats>,
        ReadStorage<'a, Inventory>,
        ReadStorage<'a, Client>,
    );

    const NAME: &'static str = "rtsim::quest_givers";
    const ORIGIN: Origin = Origin::Server;
    const PHASE: Phase = Phase::Create;

    fn run(
        job: &mut Job<Self>,
        (entities, time, rtsim, actor_ids, positions, stats, inventories, clients): Self::SystemData,
    ) {
        let this = &mut *job.own;
        if time.0 < this.next_sync {
            return;
        }
        this.next_sync = time.0 + SYNC_INTERVAL_SECS;

        this.last_sent
            .retain(|entity, _| entities.is_alive(*entity) && clients.contains(*entity));

        // Only loaded NPCs have an inventory to pay the deposit with, and they
        // are the only ones a player can reach to talk to anyway.
        let data = rtsim.state().data();
        let coin = ItemResource::Coin.to_equivalent_item_def();
        let givers = (&actor_ids, &positions, &stats, &inventories)
            .join()
            .filter(|(actor_id, _, _, inventory)| {
                data.actors.get(**actor_id).is_some_and(|actor| {
                    actor.npc().is_some_and(|npc| {
                        offers_quests(npc.job.as_ref(), &actor.role, inventory.item_count(&coin))
                    })
                })
            })
            .map(|(actor_id, pos, stats, _)| marker(*actor_id, pos.0.xy(), stats.name.clone()))
            .collect::<Vec<_>>();

        for (entity, player_pos, client) in (&entities, &positions, &clients).join() {
            let near = givers
                .iter()
                .filter(|giver| in_range(player_pos.0.xy(), giver.wpos))
                .cloned()
                .collect::<Vec<_>>();
            if this.last_sent.get(&entity) != Some(&near) {
                client.send_fallible(ServerGeneral::QuestGivers(near.clone()));
                this.last_sent.insert(entity, near);
            }
        }
    }
}
