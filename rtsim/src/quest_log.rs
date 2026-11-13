use crate::data::{
    Actors, Quests, Sites,
    quest::{CourierQuest, Payload, Quest, QuestKind, Recipient},
};
use common::{
    quest_log::{
        CourierTask, QuestItem, QuestPoint, QuestPointKind, QuestStatus, QuestSummary,
        QuestSummaryKind,
    },
    resources::Time,
    rtsim::{ActorId, SiteId},
    terrain::CoordinateConversions,
};

pub fn quest_log(
    actors: &Actors,
    quests: &Quests,
    sites: &Sites,
    player: ActorId,
    now: Time,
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
            let quest = quests.get(id).filter(|q| is_open(q, actors, now))?;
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

/// Whether the quest can still be done (#10). Only its arbiter resolves it,
/// and rtsim removes dead NPCs, so a quest whose arbiter is gone would stay
/// unresolved forever. A quest past its deadline is over too, even before the
/// arbiter gets round to resolving it.
fn is_open(quest: &Quest, actors: &Actors, now: Time) -> bool {
    quest.resolution().is_none()
        && actors
            .get(quest.arbiter)
            .is_some_and(|arbiter| !arbiter.is_present_and_dead())
        && quest.timeout.is_none_or(|deadline| now.0 < deadline.0)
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
