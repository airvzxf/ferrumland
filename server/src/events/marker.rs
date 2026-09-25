use super::{ServerEvent, event_dispatch};
use common::{
    event::MarkerUpdateEvent,
    rtsim::{Dialogue, DialogueId, DialogueKind},
    uid::{IdMaps, Uid},
};
use common_net::msg::ServerGeneral;
use rand::RngExt;
use specs::{DispatcherBuilder, ReadExpect, ReadStorage};
use std::num::NonZeroU64;
use tracing::debug;

impl ServerEvent for MarkerUpdateEvent {
    type SystemData<'a> = (
        ReadExpect<'a, IdMaps>,
        ReadStorage<'a, Uid>,
        ReadStorage<'a, crate::Client>,
    );

    fn handle(
        events: impl ExactSizeIterator<Item = Self>,
        (id_maps, uids, clients): Self::SystemData<'_>,
    ) {
        for MarkerUpdateEvent {
            sender,
            recipient,
            marker,
        } in events
        {
            let Some(recipient_entity) = id_maps.rtsim_entity(recipient) else {
                debug!(
                    ?recipient,
                    "dropped MarkerUpdateEvent: recipient has no ECS entity"
                );
                continue;
            };
            let Some(client) = clients.get(recipient_entity) else {
                continue;
            };

            let sender_uid = id_maps
                .rtsim_entity(sender)
                .and_then(|e| uids.get(e).copied())
                .unwrap_or(Uid(NonZeroU64::new(1).unwrap()));

            client.send_fallible(ServerGeneral::Dialogue(
                sender_uid,
                Dialogue {
                    id: DialogueId(rand::rng().random()),
                    kind: DialogueKind::Marker(marker),
                }
                .into_validated_unchecked(),
            ));
        }
    }
}

pub(super) fn register_event_systems(builder: &mut DispatcherBuilder) {
    event_dispatch::<MarkerUpdateEvent>(builder, &[]);
}
