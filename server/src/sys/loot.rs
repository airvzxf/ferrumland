use super::loot_vanish::{self, Fate};
use common::{
    comp::{LootOwner, group::GroupManager, loot_owner::LootOwnerKind},
    event::{DeleteEvent, EmitExt},
    event_emitters,
    uid::IdMaps,
};
use common_ecs::{Job, Origin, Phase, System};
use specs::{Entities, Entity, Join, Read, WriteStorage};
use tracing::debug;

event_emitters! {
    struct Events[Emitters] {
        delete: DeleteEvent,
    }
}

// This system manages loot that exists in the world
#[derive(Default)]
pub struct Sys;
impl<'a> System<'a> for Sys {
    type SystemData = (
        Entities<'a>,
        Events<'a>,
        WriteStorage<'a, LootOwner>,
        Read<'a, IdMaps>,
        Read<'a, GroupManager>,
    );

    const NAME: &'static str = "loot";
    const ORIGIN: Origin = Origin::Server;
    const PHASE: Phase = Phase::Create;

    fn run(
        _job: &mut Job<Self>,
        (entities, events, mut loot_owners, id_maps, group_manager): Self::SystemData,
    ) {
        let mut emitters = events.get_emitters();
        // Find and remove expired loot ownership. Loot ownership is expired when either
        // the expiry time has passed, or the owner no longer exists. Loot from a kill
        // vanishes instead, and only when its time runs out (ferrumland #112).
        let fates = (&entities, &loot_owners)
            .join()
            .map(|(entity, loot_owner)| {
                let owner_gone = match loot_owner.owner() {
                    LootOwnerKind::Player(uid) => id_maps
                        .uid_entity(uid)
                        .is_none_or(|entity| !entities.is_alive(entity)),
                    LootOwnerKind::Group(group) => {
                        // Special alignment groups (NPC and ENEMY) aren't tracked by the group
                        // manager, check them separately here
                        !group.is_special() && group_manager.group_info(group).is_none()
                    },
                };
                let fate =
                    loot_vanish::fate(loot_owner.vanishes(), loot_owner.expired(), owner_gone);
                (entity, fate)
            })
            .filter(|(_, fate)| *fate != Fate::Keep)
            .collect::<Vec<(Entity, Fate)>>();

        if !&fates.is_empty() {
            debug!("Ending {} loot ownerships", fates.len());
        }

        for (entity, fate) in fates {
            match fate {
                Fate::Vanish => emitters.emit(DeleteEvent(entity)),
                Fate::Free | Fate::Keep => {
                    loot_owners.remove(entity);
                },
            }
        }
    }
}
