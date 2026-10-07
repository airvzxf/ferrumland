use super::{img_ids::Imgs, map::ExtraMarker};
use common::{
    comp::Content,
    map::Marker,
    quest_log::{QuestLogDiff, QuestStatus, QuestSummary, QuestSummaryKind},
    rtsim::QuestId,
    terrain::TerrainChunkSize,
    vol::RectVolSize,
};
use conrod_core::{Color, image};
use hashbrown::HashSet;
use vek::Vec2;

pub const READY_COLOR: Color = Color::Rgba(0.3, 1.0, 0.85, 1.0);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum QuestIcon {
    Slay,
    Escort,
    Courier,
    Claim,
}

impl QuestIcon {
    pub fn of(quest: &QuestSummary) -> Self {
        match (quest.status, &quest.kind) {
            (QuestStatus::ReadyToClaim, _) => Self::Claim,
            (_, QuestSummaryKind::Slay { .. }) => Self::Slay,
            (_, QuestSummaryKind::Escort { .. }) => Self::Escort,
            (_, QuestSummaryKind::Courier { .. }) => Self::Courier,
        }
    }

    pub fn img(self, imgs: &Imgs) -> image::Id {
        match self {
            Self::Slay => imgs.chat_kill_small,
            Self::Escort => imgs.chat_faction_small,
            Self::Courier => imgs.chat_say_small,
            Self::Claim => imgs.quest_ico,
        }
    }
}

#[derive(Debug, Default)]
pub struct QuestTracking {
    hidden: HashSet<QuestId>,
}

impl QuestTracking {
    pub fn is_tracked(&self, id: QuestId) -> bool { !self.hidden.contains(&id) }

    pub fn toggle(&mut self, id: QuestId) {
        if !self.hidden.remove(&id) {
            self.hidden.insert(id);
        }
    }

    pub fn forget_missing(&mut self, log: &[QuestSummary]) {
        self.hidden.retain(|id| log.iter().any(|q| q.id == *id));
    }
}

pub fn tracked_markers(log: &[QuestSummary], tracking: &QuestTracking) -> Vec<(Marker, QuestIcon)> {
    log.iter()
        .filter(|q| tracking.is_tracked(q.id))
        .flat_map(|q| {
            let icon = QuestIcon::of(q);
            q.markers().into_iter().map(move |m| (m, icon))
        })
        .collect()
}

pub fn remove_superseded_markers(extra_markers: &mut Vec<ExtraMarker>, log: &[QuestSummary]) {
    let current = log
        .iter()
        .flat_map(QuestSummary::markers)
        .collect::<Vec<_>>();
    extra_markers.retain(|em| !current.iter().any(|m| m.is_same(&em.marker)));
}

pub fn notifications(diff: &QuestLogDiff) -> Vec<Content> {
    [
        ("quest-log-started", &diff.started),
        ("quest-log-ready", &diff.ready_to_claim),
        ("quest-log-ended", &diff.ended),
    ]
    .into_iter()
    .flat_map(|(key, quests)| {
        quests
            .iter()
            .map(move |q| Content::localized(key).with_arg("title", q.title()))
    })
    .collect()
}

pub fn drag_to_center(player: Vec2<f32>, target: Vec2<i32>) -> Vec2<f64> {
    (player.as_::<f64>() - target.as_::<f64>()) / TerrainChunkSize::RECT_SIZE.as_::<f64>()
}

pub const TRACKER_MAX_ROWS: usize = 5;

pub struct TrackerRow<'a> {
    pub quest: &'a QuestSummary,
    pub icon: QuestIcon,
    pub distance: Option<f32>,
    pub direction: Option<Vec2<f32>>,
}

pub struct Tracker<'a> {
    pub rows: Vec<TrackerRow<'a>>,
    pub more: usize,
}

/// Tracked quests nearest first (quests without a point last, ties by id),
/// capped at [`TRACKER_MAX_ROWS`]; `more` counts the ones left out.
pub fn tracker<'a>(
    log: &'a [QuestSummary],
    tracking: &QuestTracking,
    player: Vec2<f32>,
    yaw: f32,
) -> Tracker<'a> {
    let mut rows = log
        .iter()
        .filter(|q| tracking.is_tracked(q.id))
        .map(|quest| {
            let target = quest.focus().map(|p| p.as_::<f32>());
            TrackerRow {
                quest,
                icon: QuestIcon::of(quest),
                distance: target.map(|t| t.distance(player)),
                direction: target.and_then(|t| screen_direction(player, t, yaw)),
            }
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| {
        let dist = |r: &TrackerRow| r.distance.unwrap_or(f32::INFINITY);
        dist(a)
            .total_cmp(&dist(b))
            .then(a.quest.id.0.cmp(&b.quest.id.0))
    });
    let more = rows.len().saturating_sub(TRACKER_MAX_ROWS);
    rows.truncate(TRACKER_MAX_ROWS);
    Tracker { rows, more }
}

/// Unit vector towards `target` as seen from the camera: +y is straight
/// ahead, +x is to the right. Same transform the minimap uses for markers.
pub fn screen_direction(player: Vec2<f32>, target: Vec2<f32>, yaw: f32) -> Option<Vec2<f32>> {
    let d = target - player;
    (d.magnitude() >= 1.0).then(|| {
        (Vec2::unit_x().rotated_z(yaw) * d.x + Vec2::unit_y().rotated_z(yaw) * d.y).normalized()
    })
}

pub fn distance_text(meters: f32) -> String {
    if meters.round() < 1000.0 {
        format!("{:.0} m", meters)
    } else {
        format!("{:.1} km", meters / 1000.0)
    }
}

/// Arrow outline pointing along `dir`: tip, right corner, notch, left corner.
pub fn arrow_points(center: Vec2<f64>, dir: Vec2<f32>, size: f64) -> [[f64; 2]; 4] {
    let fwd = dir.as_::<f64>() * size;
    let right = Vec2::new(fwd.y, -fwd.x);
    [
        center + fwd,
        center - fwd * 0.7 + right * 0.8,
        center - fwd * 0.3,
        center - fwd * 0.7 - right * 0.8,
    ]
    .map(Vec2::into_array)
}

#[cfg(test)] mod tests;
