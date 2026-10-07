use crate::data::{
    Actors, Quests, Sites,
    quest::{CourierQuest, Payload, QuestKind, Recipient},
};
use common::{
    quest_log::{
        CourierTask, QuestItem, QuestPoint, QuestPointKind, QuestStatus, QuestSummary,
        QuestSummaryKind,
    },
    rtsim::{ActorId, SiteId},
    terrain::CoordinateConversions,
};

pub fn quest_log(
    actors: &Actors,
    quests: &Quests,
    sites: &Sites,
    player: ActorId,
    site_name: impl Fn(SiteId) -> Option<String>,
) -> Vec<QuestSummary> {
    let name_of = |id: ActorId| actors.get(id).and_then(|a| a.get_name());
    let point_at = |kind: QuestPointKind, id: ActorId| {
        actors.get(id).map(|a| QuestPoint {
            kind,
            wpos: a.wpos.xy().as_(),
            actor: Some(id),
        })
    };

    let mut log = quests
        .related_to(player)
        .filter_map(|id| {
            let quest = quests.get(id)?;
            let (kind, giver, status, points) = match &quest.kind {
                QuestKind::Slay { target, slayer } if *slayer == player => {
                    let target_actor = actors.get(*target);
                    let (status, point) = match target_actor {
                        Some(_) => (
                            QuestStatus::Active,
                            point_at(QuestPointKind::Target, *target),
                        ),
                        None => (
                            QuestStatus::ReadyToClaim,
                            point_at(QuestPointKind::Giver, quest.arbiter),
                        ),
                    };
                    (
                        QuestSummaryKind::Slay {
                            target: target_actor.map(|a| a.body),
                        },
                        quest.arbiter,
                        status,
                        point.into_iter().collect(),
                    )
                },
                QuestKind::Escort {
                    escortee,
                    escorter,
                    to,
                } if *escorter == player => (
                    QuestSummaryKind::Escort {
                        destination: site_name(*to),
                    },
                    *escortee,
                    QuestStatus::Active,
                    point_at(QuestPointKind::Escortee, *escortee)
                        .into_iter()
                        .chain(sites.get(*to).map(|site| QuestPoint {
                            kind: QuestPointKind::Destination,
                            wpos: site.wpos,
                            actor: None,
                        }))
                        .collect(),
                ),
                QuestKind::Courier { instance } if instance.messenger == player => (
                    QuestSummaryKind::Courier {
                        task: courier_task(instance.kind),
                        recipient_name: name_of(quest.arbiter),
                        destination: instance.target_site.and_then(&site_name),
                    },
                    instance.source_actor,
                    QuestStatus::Active,
                    instance
                        .spot
                        .map(|chunk| QuestPoint {
                            kind: QuestPointKind::Spot,
                            wpos: chunk.cpos_to_wpos(),
                            actor: None,
                        })
                        .into_iter()
                        .chain(point_at(QuestPointKind::Recipient, quest.arbiter))
                        .collect(),
                ),
                _ => return None,
            };
            Some(QuestSummary {
                id,
                kind,
                giver_name: name_of(giver),
                reward: quest
                    .deposit()
                    .map(|(item, amount)| (item, amount.floor() as u32)),
                deadline: quest.timeout,
                status,
                points,
            })
        })
        .collect::<Vec<_>>();
    log.sort_by_key(|q| q.id.0);
    log
}

fn courier_task(kind: CourierQuest) -> CourierTask {
    let item = |payload| match payload {
        Payload::GnarlingCarving => QuestItem::GnarlingCarving,
        Payload::LegoomLeaf => QuestItem::LegoomLeaf,
    };
    match kind {
        CourierQuest::Message => CourierTask::Message,
        CourierQuest::Deliver {
            payload,
            recipient: Recipient::Other,
        } => CourierTask::Deliver(item(payload)),
        CourierQuest::Deliver {
            payload,
            recipient: Recipient::Giver,
        } => CourierTask::Fetch(item(payload)),
    }
}

#[cfg(test)] mod tests;
