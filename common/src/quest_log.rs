use crate::{
    comp::Body,
    map::{Marker, MarkerKind},
    resources::Time,
    rtsim::{ActorId, ItemResource, QuestId},
};
use common_i18n::Content;
use serde::{Deserialize, Serialize};
use vek::Vec2;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QuestSummary {
    pub id: QuestId,
    pub kind: QuestSummaryKind,
    pub giver_name: Option<String>,
    pub reward: Option<(ItemResource, u32)>,
    pub deadline: Option<Time>,
    pub status: QuestStatus,
    pub points: Vec<QuestPoint>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum QuestSummaryKind {
    Slay {
        target: Option<Body>,
    },
    Escort {
        destination: Option<String>,
    },
    Courier {
        recipient_name: Option<String>,
        destination: Option<String>,
    },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestStatus {
    Active,
    ReadyToClaim,
}

#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QuestPoint {
    pub kind: QuestPointKind,
    pub wpos: Vec2<i32>,
    pub actor: Option<ActorId>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QuestPointKind {
    Target,
    Giver,
    Recipient,
    Destination,
    Spot,
}

impl QuestSummary {
    pub fn title(&self) -> Content {
        match &self.kind {
            QuestSummaryKind::Slay { target } => {
                Content::localized("quest-title-slay").with_arg("target", body_name(target))
            },
            QuestSummaryKind::Escort { destination } => Content::localized("quest-title-escort")
                .with_arg("name", or_unknown(&self.giver_name, "quest-unknown-name"))
                .with_arg("place", or_unknown(destination, "quest-unknown-place")),
            QuestSummaryKind::Courier { recipient_name, .. } => {
                Content::localized("quest-title-courier")
                    .with_arg("name", or_unknown(recipient_name, "quest-unknown-name"))
            },
        }
    }

    pub fn status_text(&self) -> Content {
        match self.status {
            QuestStatus::Active => Content::localized("quest-status-active"),
            QuestStatus::ReadyToClaim => Content::localized("quest-status-ready_to_claim")
                .with_arg("name", or_unknown(&self.giver_name, "quest-unknown-name")),
        }
    }

    pub fn detail_lines(&self, now: Time) -> Vec<Content> {
        let mut lines = vec![self.title()];
        if let Some(name) = &self.giver_name {
            lines.push(Content::localized("quest-detail-giver").with_arg("name", name.as_str()));
        }
        if let Some((ItemResource::Coin, amount)) = self.reward {
            lines.push(Content::localized("quest-detail-reward").with_arg("amount", amount as u64));
        }
        if let Some(deadline) = self.deadline {
            let secs_left = deadline.0 - now.0;
            lines.push(if secs_left > 0.0 {
                Content::localized("quest-detail-time_left")
                    .with_arg("mins", (secs_left / 60.0).ceil() as u64)
            } else {
                Content::localized("quest-detail-expired")
            });
        }
        lines.push(self.status_text());
        lines
    }

    pub fn markers(&self) -> Vec<Marker> {
        self.points
            .iter()
            .map(|point| {
                let marker = Marker::at(point.wpos.as_())
                    .with_quest_flag(true)
                    .with_label(self.point_label(point.kind))
                    .with_kind(match point.kind {
                        QuestPointKind::Giver | QuestPointKind::Recipient => MarkerKind::Character,
                        _ => MarkerKind::Unknown,
                    });
                match point.actor {
                    Some(actor) => marker.with_id(actor),
                    None => marker.with_id((self.id, point.kind)),
                }
            })
            .collect()
    }

    pub fn focus(&self) -> Option<Vec2<i32>> { self.points.first().map(|p| p.wpos) }

    fn point_label(&self, kind: QuestPointKind) -> Content {
        let (key, arg, value) = match (kind, &self.kind) {
            (QuestPointKind::Target, QuestSummaryKind::Slay { target }) => {
                ("hud-map-creature-label", "body", body_name(target))
            },
            (QuestPointKind::Giver, _) => (
                "hud-map-quest-giver-label",
                "name",
                or_unknown(&self.giver_name, "quest-unknown-name"),
            ),
            (QuestPointKind::Recipient, QuestSummaryKind::Courier { recipient_name, .. }) => (
                "hud-map-character-label",
                "name",
                or_unknown(recipient_name, "quest-unknown-name"),
            ),
            (QuestPointKind::Spot, QuestSummaryKind::Courier { recipient_name, .. }) => (
                "hud-map-quest-spot-label",
                "name",
                or_unknown(recipient_name, "quest-unknown-name"),
            ),
            _ => return self.title(),
        };
        Content::localized(key).with_arg(arg, value)
    }
}

fn body_name(target: &Option<Body>) -> Content {
    target.map_or_else(|| Content::localized("noun-creature"), |b| b.localize_npc())
}

fn or_unknown(text: &Option<String>, unknown_key: &str) -> Content {
    text.clone()
        .map_or_else(|| Content::localized(unknown_key), Content::Plain)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuestLogDiff {
    pub started: Vec<QuestSummary>,
    pub ended: Vec<QuestSummary>,
    pub ready_to_claim: Vec<QuestSummary>,
}

impl QuestLogDiff {
    pub fn is_empty(&self) -> bool {
        self.started.is_empty() && self.ended.is_empty() && self.ready_to_claim.is_empty()
    }
}

pub fn diff(old: &[QuestSummary], new: &[QuestSummary]) -> QuestLogDiff {
    let missing = |a: &[QuestSummary], b: &[QuestSummary]| -> Vec<QuestSummary> {
        a.iter()
            .filter(|q| b.iter().all(|o| o.id != q.id))
            .cloned()
            .collect()
    };
    QuestLogDiff {
        started: missing(new, old),
        ended: missing(old, new),
        ready_to_claim: new
            .iter()
            .filter(|q| {
                q.status == QuestStatus::ReadyToClaim
                    && old
                        .iter()
                        .any(|o| o.id == q.id && o.status == QuestStatus::Active)
            })
            .cloned()
            .collect(),
    }
}

pub fn command_response(
    log: &[QuestSummary],
    id: Option<u64>,
    now: Time,
) -> Result<Vec<Content>, Content> {
    match id {
        None if log.is_empty() => Ok(vec![Content::localized("command-quests-empty")]),
        None => {
            let mut sorted = log.iter().collect::<Vec<_>>();
            sorted.sort_by_key(|q| q.id.0);
            Ok(std::iter::once(
                Content::localized("command-quests-header").with_arg("count", log.len() as u64),
            )
            .chain(sorted.into_iter().map(|q| {
                Content::localized("command-quests-entry")
                    .with_arg("id", q.id.0)
                    .with_arg("title", q.title())
                    .with_arg("status", q.status_text())
            }))
            .collect())
        },
        Some(id) => log
            .iter()
            .find(|q| q.id.0 == id)
            .map(|q| q.detail_lines(now))
            .ok_or_else(|| Content::localized("command-quest-not_found").with_arg("id", id)),
    }
}

#[cfg(test)] mod tests;
