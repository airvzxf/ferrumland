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
        task: CourierTask,
        recipient_name: Option<String>,
        destination: Option<String>,
    },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CourierTask {
    Message,
    /// Bring the item to someone else.
    Deliver(QuestItem),
    /// Bring the item back to the quest giver.
    Fetch(QuestItem),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QuestItem {
    GnarlingCarving,
    LegoomLeaf,
}

impl QuestItem {
    pub const ALL: [Self; 2] = [Self::GnarlingCarving, Self::LegoomLeaf];

    pub fn item_id(self) -> &'static str {
        match self {
            Self::GnarlingCarving => "common.items.quest.gnarling_carving",
            Self::LegoomLeaf => "common.items.quest.legoom_leaf",
        }
    }

    fn name(self) -> Content {
        Content::localized(match self {
            Self::GnarlingCarving => "quest-item-gnarling_carving",
            Self::LegoomLeaf => "quest-item-legoom_leaf",
        })
    }

    fn what_is_needed(self) -> Content {
        Content::localized(match self {
            Self::GnarlingCarving => "npc-response-quest-courier-gnarling-carving-what-is-needed",
            Self::LegoomLeaf => "npc-response-quest-courier-legoom-leaf-what-is-needed",
        })
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestStatus {
    Active,
    ReadyToClaim,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TimeLeft {
    Minutes(u64),
    Expired,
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
    Escortee,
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
            QuestSummaryKind::Courier {
                task,
                recipient_name,
                ..
            } => {
                let (key, item) = match task {
                    CourierTask::Message => ("quest-title-message", None),
                    CourierTask::Deliver(item) => ("quest-title-deliver", Some(item)),
                    CourierTask::Fetch(item) => ("quest-title-fetch", Some(item)),
                };
                let title = Content::localized(key)
                    .with_arg("name", or_unknown(recipient_name, "quest-unknown-name"));
                match item {
                    Some(item) => title.with_arg("item", item.name()),
                    None => title,
                }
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

    pub fn time_left(&self, now: Time) -> Option<TimeLeft> {
        let secs_left = self.deadline?.0 - now.0;
        Some(if secs_left > 0.0 {
            TimeLeft::Minutes((secs_left / 60.0).ceil() as u64)
        } else {
            TimeLeft::Expired
        })
    }

    pub fn giver_text(&self) -> Option<Content> {
        self.giver_name
            .as_ref()
            .map(|name| Content::localized("quest-detail-giver").with_arg("name", name.as_str()))
    }

    pub fn detail_lines(&self, now: Time) -> Vec<Content> {
        let mut lines = vec![self.title()];
        lines.extend(self.giver_text());
        if let Some((ItemResource::Coin, amount)) = self.reward {
            lines.push(Content::localized("quest-detail-reward").with_arg("amount", amount as u64));
        }
        lines.extend(self.time_left(now).map(|left| match left {
            TimeLeft::Minutes(mins) => {
                Content::localized("quest-detail-time_left").with_arg("mins", mins)
            },
            TimeLeft::Expired => Content::localized("quest-detail-expired"),
        }));
        lines.extend(self.what_to_do());
        lines.push(self.status_text());
        lines
    }

    /// What the quest giver answers when asked about the quest.
    pub fn what_to_do(&self) -> Option<Content> {
        let text = match &self.kind {
            QuestSummaryKind::Slay { .. } => None,
            QuestSummaryKind::Escort { destination } => destination.as_ref().map(|dst| {
                Content::localized("npc-response-quest-escort-where").with_arg("dst", dst.as_str())
            }),
            QuestSummaryKind::Courier {
                task: CourierTask::Message,
                recipient_name,
                ..
            } => Some(
                Content::localized("npc-response-quest-messenger-what-is-needed")
                    .with_arg("name", or_unknown(recipient_name, "quest-unknown-name")),
            ),
            QuestSummaryKind::Courier {
                task: CourierTask::Deliver(item) | CourierTask::Fetch(item),
                ..
            } => Some(item.what_is_needed()),
        }?;
        // Upstream keys have several wordings; tie the choice to the quest so
        // the text does not change every time it is built.
        Some(with_seed(text, self.id.0 as u16))
    }

    pub fn required_item(&self) -> Option<QuestItem> {
        match self.kind {
            QuestSummaryKind::Courier {
                task: CourierTask::Deliver(item) | CourierTask::Fetch(item),
                ..
            } => Some(item),
            _ => None,
        }
    }

    /// Points worth showing now. A delivery always shows where to find its
    /// item, and who receives it only once the player holds one (listed
    /// first, so it is the focus). A message only shows its recipient.
    pub fn active_points(&self, held: &[QuestItem]) -> Vec<&QuestPoint> {
        let of = |kind| self.points.iter().filter(move |p| p.kind == kind);
        match (&self.kind, self.required_item()) {
            (QuestSummaryKind::Courier { .. }, Some(item)) if held.contains(&item) => {
                of(QuestPointKind::Recipient)
                    .chain(of(QuestPointKind::Spot))
                    .collect()
            },
            (QuestSummaryKind::Courier { .. }, Some(_)) => of(QuestPointKind::Spot).collect(),
            (QuestSummaryKind::Courier { .. }, None) => of(QuestPointKind::Recipient).collect(),
            _ => self.points.iter().collect(),
        }
    }

    pub fn phase_text(&self, held: &[QuestItem]) -> Option<Content> {
        let QuestSummaryKind::Courier { recipient_name, .. } = &self.kind else {
            return None;
        };
        let item = self.required_item().filter(|i| held.contains(i))?;
        Some(
            Content::localized("quest-phase-take_item")
                .with_arg("item", item.name())
                .with_arg("name", or_unknown(recipient_name, "quest-unknown-name")),
        )
    }

    pub fn markers(&self, held: &[QuestItem]) -> Vec<Marker> {
        self.active_points(held)
            .into_iter()
            .map(|p| self.marker(p))
            .collect()
    }

    /// Markers for every point, whatever the phase.
    pub fn all_markers(&self) -> Vec<Marker> {
        self.points.iter().map(|p| self.marker(p)).collect()
    }

    fn marker(&self, point: &QuestPoint) -> Marker {
        let marker = Marker::at(point.wpos.as_())
            .with_quest_flag(true)
            .with_label(self.point_label(point.kind))
            .with_kind(match point.kind {
                QuestPointKind::Giver | QuestPointKind::Recipient | QuestPointKind::Escortee => {
                    MarkerKind::Character
                },
                _ => MarkerKind::Unknown,
            });
        match point.actor {
            Some(actor) => marker.with_id(actor),
            None => marker.with_id((self.id, point.kind)),
        }
    }

    pub fn focus(&self, held: &[QuestItem]) -> Option<Vec2<i32>> {
        self.active_points(held).first().map(|p| p.wpos)
    }

    fn point_label(&self, kind: QuestPointKind) -> Content {
        let (key, arg, value) = match (kind, &self.kind) {
            (QuestPointKind::Target, QuestSummaryKind::Slay { target }) => {
                ("hud-map-creature-label", "body", body_name(target))
            },
            (QuestPointKind::Escortee, _) => (
                "hud-map-quest-escortee-label",
                "name",
                or_unknown(&self.giver_name, "quest-unknown-name"),
            ),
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

fn with_seed(mut content: Content, seed: u16) -> Content {
    if let Content::Localized { seed: s, .. } = &mut content {
        *s = seed;
    }
    content
}

fn body_name(target: &Option<Body>) -> Content {
    target.map_or_else(|| Content::localized("noun-creature"), |b| b.localize_npc())
}

fn or_unknown(text: &Option<String>, unknown_key: &str) -> Content {
    text.clone()
        .map_or_else(|| Content::localized(unknown_key), Content::Plain)
}

/// What a player marked as a thief receives of a reward of `amount`: half,
/// rounded down; the NPC keeps the rest (#31).
pub fn thief_share(amount: u32) -> u32 { amount / 2 }

/// Keeps the body of slay targets that vanished from rtsim, so the title
/// still names the monster once it is dead.
pub fn keep_known_targets(old: &[QuestSummary], new: &mut [QuestSummary]) {
    for quest in new {
        if let QuestSummaryKind::Slay {
            target: target @ None,
        } = &mut quest.kind
        {
            *target = old
                .iter()
                .find(|o| o.id == quest.id)
                .and_then(|o| match o.kind {
                    QuestSummaryKind::Slay { target } => target,
                    _ => None,
                });
        }
    }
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
