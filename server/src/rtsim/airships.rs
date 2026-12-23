//! Sends every player the airship routes and where each airship is, for the
//! world map (ferrumland #5, #6).

use super::RtSim;
use crate::client::Client;
use common::{comp::Presence, map_airships::AirshipMap, resources::Time};
use common_ecs::{Job, Origin, Phase, System};
use common_net::msg::ServerGeneral;
use rtsim::airship_map::{route_docks, ship_pos};
use slotmap::Key;
use specs::{Join, Read, ReadExpect, ReadStorage};
use std::sync::Arc;
use world::World;

const SYNC_INTERVAL_SECS: f64 = 3.0;

#[derive(Default)]
pub struct Sys {
    next_sync: f64,
}

impl<'a> System<'a> for Sys {
    type SystemData = (
        Read<'a, Time>,
        ReadExpect<'a, RtSim>,
        ReadExpect<'a, Arc<World>>,
        ReadStorage<'a, Client>,
        ReadStorage<'a, Presence>,
    );

    const NAME: &'static str = "rtsim::airships";
    const ORIGIN: Origin = Origin::Server;
    const PHASE: Phase = Phase::Create;

    fn run(job: &mut Job<Self>, (time, rtsim, world, clients, presences): Self::SystemData) {
        let this = &mut *job.own;
        if time.0 < this.next_sync {
            return;
        }
        this.next_sync = time.0 + SYNC_INTERVAL_SECS;

        let airships = &world.civs().airships;
        let routes = airships
            .routes
            .iter()
            .map(|route| {
                route_docks(&route.legs, |dock| {
                    airships
                        .airship_docks
                        .get(dock)
                        .map_or_else(Default::default, |d| d.center)
                })
            })
            .collect();
        // Captains fly the airships: rtsim knows where each one is, loaded or
        // not, and which leg of its route it flies.
        let data = rtsim.state().data();
        let mut ships = data
            .airship_sim
            .assigned_routes
            .iter()
            .filter_map(|(captain, (route_index, _))| {
                let actor = data.actors.get(*captain)?;
                let controller = &actor.npc()?.controller;
                let (leg, phase) = controller.current_airship_pilot_leg?;
                let phase_left = controller
                    .airship_phase_end
                    .map(|end| (end - time.0).max(0.0) as f32);
                let route = airships.routes.get(*route_index)?;
                Some(ship_pos(
                    &route.legs,
                    captain.data().as_ffi(),
                    *route_index,
                    leg,
                    phase,
                    actor.wpos.xy(),
                    phase_left,
                ))
            })
            .collect::<Vec<_>>();
        // Same order every time, whatever the hash map's
        ships.sort_by_key(|ship| (ship.route, ship.leg, ship.id));
        let map = AirshipMap { routes, ships };
        tracing::debug!(
            routes = map.routes.len(),
            ships = map.ships.len(),
            captains = data.airship_sim.assigned_routes.len(),
            "Airship map"
        );

        // Only players in game: the message is a game one
        for (client, _) in (&clients, &presences).join() {
            client.send_fallible(ServerGeneral::Airships(map.clone()));
        }
    }
}
