use super::map::ExtraMarker;
use common::{
    comp::Content,
    map::Marker,
    quest_log::{QuestLogDiff, QuestSummary},
    rtsim::QuestId,
    terrain::TerrainChunkSize,
    vol::RectVolSize,
};
use hashbrown::HashSet;
use vek::Vec2;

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

pub fn tracked_markers(log: &[QuestSummary], tracking: &QuestTracking) -> Vec<Marker> {
    log.iter()
        .filter(|q| tracking.is_tracked(q.id))
        .flat_map(QuestSummary::markers)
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

#[cfg(test)] mod tests;
