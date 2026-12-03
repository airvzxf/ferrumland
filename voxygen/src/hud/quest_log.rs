use super::{img_ids::Imgs, item_imgs::ItemImgs, map::ExtraMarker, quest_view::Change};
use client::Client;
use common::{
    comp::{Content, ItemKey, item::ItemDefinitionIdOwned},
    map::{Marker, MarkerFlags, MarkerKind},
    quest_log::{
        CourierTask, QuestItem, QuestLogDiff, QuestPointKind, QuestStatus, QuestSummary,
        QuestSummaryKind, TimeLeft, thief_share,
    },
    resources::Time,
    rtsim::{ItemResource, QuestId},
    terrain::TerrainChunkSize,
    vol::RectVolSize,
};
use conrod_core::{Color, UiCell, image, widget};
use hashbrown::HashSet;
use vek::Vec2;

pub const READY_COLOR: Color = Color::Rgba(0.3, 1.0, 0.85, 1.0);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum QuestIcon {
    Slay,
    Escort,
    Message,
    Item(QuestItem),
    /// Where to find a quest item.
    Spot(QuestItem),
    Destination,
    Claim,
}

impl QuestIcon {
    pub fn of(quest: &QuestSummary) -> Self {
        match (quest.status, &quest.kind) {
            (QuestStatus::ReadyToClaim, _) => Self::Claim,
            (_, QuestSummaryKind::Slay { .. }) => Self::Slay,
            (_, QuestSummaryKind::Escort { .. }) => Self::Escort,
            (_, QuestSummaryKind::Courier { task, .. }) => match task {
                CourierTask::Message => Self::Message,
                CourierTask::Deliver(item) | CourierTask::Fetch(item) => Self::Item(*item),
            },
        }
    }

    pub fn of_point(quest: &QuestSummary, kind: QuestPointKind) -> Self {
        match kind {
            QuestPointKind::Spot => quest.required_item().map_or(Self::of(quest), Self::Spot),
            QuestPointKind::Destination => Self::Destination,
            _ => Self::of(quest),
        }
    }

    pub fn img(self, imgs: &Imgs, item_imgs: &ItemImgs) -> image::Id {
        match self {
            Self::Slay => imgs.chat_kill_small,
            Self::Escort => imgs.chat_faction_small,
            Self::Message => imgs.chat_say_small,
            Self::Item(item) => {
                item_imgs.img_ids_or_not_found_img(ItemKey::Simple(item.item_id().to_string()))[0]
            },
            Self::Spot(_) => imgs.mmap_site_gnarling,
            Self::Destination => imgs.sp_indicator_arrow,
            Self::Claim => imgs.quest_ico,
        }
    }
}

/// What the map, minimap and tracker need besides the client.
#[derive(Copy, Clone)]
pub struct QuestUi<'a> {
    pub tracking: &'a QuestTracking,
    pub view: &'a super::quest_view::QuestView,
    pub item_imgs: &'a ItemImgs,
}

impl QuestUi<'_> {
    pub fn markers(&self, client: &Client) -> Vec<(Marker, QuestIcon, QuestId)> {
        tracked_markers(client.quest_log(), self.tracking, &held_items(client))
    }

    pub fn img(&self, icon: QuestIcon, imgs: &Imgs) -> image::Id { icon.img(imgs, self.item_imgs) }

    /// Focus for a left click on a map icon, but not for a drag of the map
    /// that started on it. `press` keeps where the button went down.
    pub fn clicked(
        &self,
        client: &Client,
        id: QuestId,
        ui: &UiCell,
        icon: widget::Id,
        press: &mut Option<[f64; 2]>,
    ) -> Option<Change> {
        let input = ui.widget_input(icon);
        let mouse = ui.global_input().current.mouse.xy;
        if input.presses().mouse().left().next().is_some() {
            *press = Some(mouse);
        }
        (input.clicks().left().next().is_some() && press.is_some_and(|p| is_click(p, mouse)))
            .then(|| Change::Focus(id, client.state().get_time()))
    }
}

/// Quest items in the player's inventory.
pub fn held_items(client: &Client) -> Vec<QuestItem> {
    let inventories = client.inventories();
    let Some(inv) = inventories.get(client.entity()) else {
        return Vec::new();
    };
    QuestItem::ALL
        .into_iter()
        .filter(|item| {
            inv.get_slot_of_item_by_def_id(&ItemDefinitionIdOwned::Simple(
                item.item_id().to_string(),
            ))
            .is_some()
        })
        .collect()
}

#[derive(Debug, Default)]
pub struct QuestTracking {
    hidden: HashSet<QuestId>,
}

impl QuestTracking {
    pub fn is_tracked(&self, id: QuestId) -> bool { !self.hidden.contains(&id) }

    pub fn set(&mut self, id: QuestId, tracked: bool) {
        if tracked {
            self.hidden.remove(&id);
        } else {
            self.hidden.insert(id);
        }
    }

    pub fn toggle(&mut self, id: QuestId) {
        if !self.hidden.remove(&id) {
            self.hidden.insert(id);
        }
    }

    pub fn forget_missing(&mut self, log: &[QuestSummary]) {
        self.hidden.retain(|id| log.iter().any(|q| q.id == *id));
    }
}

pub fn tracked_markers(
    log: &[QuestSummary],
    tracking: &QuestTracking,
    held: &[QuestItem],
) -> Vec<(Marker, QuestIcon, QuestId)> {
    let mut spots = Vec::new();
    log.iter()
        .filter(|q| tracking.is_tracked(q.id))
        .flat_map(|q| {
            q.active_points(held)
                .into_iter()
                .zip(q.markers(held))
                .map(move |(p, m)| (*p, m, QuestIcon::of_point(q, p.kind), q.id))
        })
        // Quests sharing a spot draw it once, for the first of them.
        .filter(|(p, ..)| {
            p.kind != QuestPointKind::Spot || {
                let new = !spots.contains(&p.wpos);
                spots.push(p.wpos);
                new
            }
        })
        .map(|(_, m, icon, id)| (m, icon, id))
        .collect()
}

pub fn remove_superseded_markers(extra_markers: &mut Vec<ExtraMarker>, log: &[QuestSummary]) {
    let current = log
        .iter()
        .flat_map(QuestSummary::all_markers)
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

pub const MARKER_MIN: f32 = 12.0;
pub const MARKER_MAX: f32 = 24.0;

/// Side of a quest icon on the world map, in pixels. Unlike site icons it
/// stops growing past `MARKER_MAX`, so zooming in pulls stacked icons apart.
pub fn marker_size(zoom: f64) -> f32 { (zoom as f32 * 8.0 * 1.2).clamp(MARKER_MIN, MARKER_MAX) }

/// Side of any marker on the world map, in pixels. Markers an NPC hands out
/// (quest icons, "last known location" of someone) use `marker_size`; site
/// icons keep growing with the zoom. Courier quests hand out character
/// markers without the quest flag, so a person is always capped too, and so
/// is every NPC that would offer a quest (#9) or is after the player (#51).
pub fn map_icon_size(marker: &Marker, zoom: f64) -> f32 {
    if marker
        .flags
        .intersects(MarkerFlags::IS_QUEST | MarkerFlags::IS_QUEST_GIVER | MarkerFlags::IS_PURSUER)
        || marker.kind == MarkerKind::Character
    {
        marker_size(zoom)
    } else {
        zoom as f32 * 8.0 * 1.2
    }
}

/// Side of a minimap icon, in pixels.
pub const MINIMAP_ICON_SIZE: f64 = 20.0;
/// Quest givers and pursuers (#51) crowd a town, so their minimap icon is
/// smaller (#9).
pub const MINIMAP_GIVER_SIZE: f64 = 14.0;

/// Side of any marker on the minimap, in pixels.
pub fn minimap_icon_size(marker: &Marker) -> f64 {
    if marker
        .flags
        .intersects(MarkerFlags::IS_QUEST_GIVER | MarkerFlags::IS_PURSUER)
    {
        MINIMAP_GIVER_SIZE
    } else {
        MINIMAP_ICON_SIZE
    }
}

/// How far, in pixels, the mouse may move between press and release on a
/// quest icon for it to count as a click rather than a drag of the map.
pub const CLICK_SLOP: f64 = 4.0;

/// conrod reports a click whenever press and release land on the same
/// widget, and a map icon moves with the map while dragged.
pub fn is_click(press: [f64; 2], release: [f64; 2]) -> bool {
    Vec2::<f64>::from(press).distance(Vec2::from(release)) <= CLICK_SLOP
}

pub fn drag_to_center(player: Vec2<f32>, target: Vec2<i32>) -> Vec2<f64> {
    (player.as_::<f64>() - target.as_::<f64>()) / TerrainChunkSize::RECT_SIZE.as_::<f64>()
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LineStyle {
    Reward,
    Time,
    Expired,
    Distance,
    Giver,
    Status,
    Ready,
    Description,
    Phase,
}

impl LineStyle {
    pub fn color(self) -> Color {
        match self {
            Self::Reward => Color::Rgba(1.0, 0.82, 0.35, 1.0),
            Self::Time => Color::Rgba(0.62, 0.82, 1.0, 1.0),
            Self::Expired => Color::Rgba(1.0, 0.45, 0.4, 1.0),
            Self::Distance => Color::Rgba(0.82, 0.82, 0.82, 1.0),
            Self::Giver => super::TEXT_COLOR,
            Self::Status => Color::Rgba(0.55, 0.9, 0.55, 1.0),
            Self::Ready | Self::Phase => READY_COLOR,
            Self::Description => Color::Rgba(0.72, 0.72, 0.72, 1.0),
        }
    }
}

/// Always-visible facts under a quest title: reward, time left, distance.
/// A player marked as a thief sees the halved reward they will actually get
/// (#31).
pub fn facts(
    quest: &QuestSummary,
    now: Time,
    distance: Option<f32>,
    thief: bool,
) -> Vec<(LineStyle, Content)> {
    let reward = match quest.reward {
        Some((ItemResource::Coin, amount)) if thief => Some((
            LineStyle::Reward,
            Content::localized("quest-fact-reward-thief")
                .with_arg("amount", thief_share(amount) as u64),
        )),
        Some((ItemResource::Coin, amount)) => Some((
            LineStyle::Reward,
            Content::localized("quest-fact-reward").with_arg("amount", amount as u64),
        )),
        _ => None,
    };
    let time = quest.time_left(now).map(|left| match left {
        TimeLeft::Minutes(mins) => (
            LineStyle::Time,
            Content::localized("quest-fact-time_left").with_arg("mins", mins),
        ),
        TimeLeft::Expired => (LineStyle::Expired, Content::localized("quest-fact-expired")),
    });
    let distance = distance.map(|d| (LineStyle::Distance, Content::Plain(distance_text(d))));
    [reward, time, distance].into_iter().flatten().collect()
}

/// Lines shown when a quest is opened: giver, status, what to do, phase.
pub fn details(quest: &QuestSummary, held: &[QuestItem]) -> Vec<(LineStyle, Content)> {
    let status = match quest.status {
        QuestStatus::Active => LineStyle::Status,
        QuestStatus::ReadyToClaim => LineStyle::Ready,
    };
    [
        quest.giver_text().map(|c| (LineStyle::Giver, c)),
        Some((status, quest.status_text())),
        quest.what_to_do().map(|c| (LineStyle::Description, c)),
        quest.phase_text(held).map(|c| (LineStyle::Phase, c)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Top and right margins that put the tracker under the minimap frame,
/// mirroring how `minimap.rs` sizes and places it.
pub fn tracker_margins(minimap_pos: Vec2<f64>, scale: f64, minimap_shown: bool) -> [f64; 2] {
    let scale = if scale <= 0.0 { 1.5 } else { scale };
    let height = if minimap_shown { 190.0 } else { 18.0 } * scale;
    [minimap_pos.y + height + 6.0, minimap_pos.x]
}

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
/// capped at `max_rows`; `more` counts the ones left out.
pub fn tracker<'a>(
    log: &'a [QuestSummary],
    tracking: &QuestTracking,
    held: &[QuestItem],
    player: Vec2<f32>,
    yaw: f32,
    max_rows: usize,
) -> Tracker<'a> {
    let mut rows = log
        .iter()
        .filter(|q| tracking.is_tracked(q.id))
        .map(|quest| {
            let target = quest.focus(held).map(|p| p.as_::<f32>());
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
    let more = rows.len().saturating_sub(max_rows);
    rows.truncate(max_rows);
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
