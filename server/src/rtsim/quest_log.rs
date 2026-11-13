use super::RtSim;
use crate::{Server, client::Client};
use common::{
    cmd::ServerChatCommand,
    comp::{ChatType, Content},
    quest_log::{QuestSummary, command_response},
    resources::Time,
    rtsim::{ActorId, QuestId},
};
use common_ecs::{Job, Origin, Phase, System};
use common_net::msg::ServerGeneral;
use hashbrown::HashMap;
use specs::{Entities, Entity as EcsEntity, Join, Read, ReadExpect, ReadStorage, WorldExt};
use tracing::debug;

const SYNC_INTERVAL_SECS: f64 = 1.0;

fn build_log(
    rtsim: &RtSim,
    index: &world::IndexOwned,
    player: ActorId,
    now: Time,
) -> Vec<QuestSummary> {
    let data = rtsim.state().data();
    let index = index.as_index_ref();
    ::rtsim::quest_log::quest_log(
        &data.actors,
        &data.quests,
        &data.sites,
        player,
        now,
        |site| {
            let world_site = data.sites.get(site)?.world_site?;
            index.sites.get(world_site).name().map(str::to_string)
        },
    )
}

#[derive(Default)]
pub struct Sys {
    last_sent: HashMap<EcsEntity, Vec<QuestSummary>>,
    next_sync: f64,
}

impl<'a> System<'a> for Sys {
    type SystemData = (
        Entities<'a>,
        Read<'a, Time>,
        ReadExpect<'a, RtSim>,
        ReadExpect<'a, world::IndexOwned>,
        ReadStorage<'a, ActorId>,
        ReadStorage<'a, Client>,
    );

    const NAME: &'static str = "rtsim::quest_log";
    const ORIGIN: Origin = Origin::Server;
    const PHASE: Phase = Phase::Create;

    fn run(
        job: &mut Job<Self>,
        (entities, time, rtsim, index, actor_ids, clients): Self::SystemData,
    ) {
        let this = &mut *job.own;
        if time.0 < this.next_sync {
            return;
        }
        this.next_sync = time.0 + SYNC_INTERVAL_SECS;

        this.last_sent
            .retain(|entity, _| entities.is_alive(*entity) && clients.contains(*entity));

        for (entity, actor, client) in (&entities, &actor_ids, &clients).join() {
            let log = build_log(&rtsim, &index, *actor, *time);
            if this.last_sent.get(&entity) != Some(&log) {
                debug!(?entity, quests = log.len(), "quest_log: sent");
                client.send_fallible(ServerGeneral::QuestLog(log.clone()));
                this.last_sent.insert(entity, log);
            }
        }
    }
}

pub fn handle_quest_command(
    server: &mut Server,
    client: EcsEntity,
    _target: EcsEntity,
    args: Vec<String>,
    action: &ServerChatCommand,
) -> Result<(), Content> {
    let id = match action {
        ServerChatCommand::Quest => Some(
            args.first()
                .and_then(|arg| arg.parse::<u64>().ok())
                .ok_or_else(|| action.help_content())?,
        ),
        _ => None,
    };

    let ecs = server.state.ecs();
    let now = *ecs.read_resource::<Time>();
    let log = ecs
        .read_storage::<ActorId>()
        .get(client)
        .map(|actor| {
            build_log(
                &ecs.read_resource::<RtSim>(),
                &ecs.read_resource::<world::IndexOwned>(),
                *actor,
                now,
            )
        })
        .unwrap_or_default();

    for line in command_response(&log, id, now)? {
        server.notify_client(
            client,
            ServerGeneral::server_msg(ChatType::CommandInfo, line),
        );
    }
    Ok(())
}

/// Gives up one of the player's quests (#11). The quest log panel sends it.
pub fn handle_quest_abandon_command(
    server: &mut Server,
    client: EcsEntity,
    _target: EcsEntity,
    args: Vec<String>,
    action: &ServerChatCommand,
) -> Result<(), Content> {
    let id = args
        .first()
        .and_then(|arg| arg.parse::<u64>().ok())
        .ok_or_else(|| action.help_content())?;
    let not_found = || Content::localized("command-quest-not_found").with_arg("id", id);

    let ecs = server.state.ecs();
    let now = *ecs.read_resource::<Time>();
    let actor = *ecs
        .read_storage::<ActorId>()
        .get(client)
        .ok_or_else(not_found)?;
    let abandoned = {
        let rtsim = ecs.read_resource::<RtSim>();
        let mut data = rtsim.state().data_mut();
        let data = &mut *data;
        ::rtsim::quest_log::abandon(&mut data.quests, &data.actors, actor, QuestId(id), now)
    };
    if !abandoned {
        return Err(not_found());
    }
    server.notify_client(
        client,
        ServerGeneral::server_msg(
            ChatType::CommandInfo,
            Content::localized("command-quest_abandon-done").with_arg("id", id),
        ),
    );
    Ok(())
}
