use super::quest_log::QuestTracking;
use common::{
    cmd::ServerChatCommand,
    quest_log::{CourierTask, QuestItem, QuestStatus, QuestSummary, QuestSummaryKind},
    resources::Time,
    rtsim::QuestId,
};
use vek::Vec2;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SortKey {
    Reward,
    Time,
    Distance,
    Kind,
    Status,
}

impl SortKey {
    pub const ALL: [Self; 5] = [
        Self::Reward,
        Self::Time,
        Self::Distance,
        Self::Kind,
        Self::Status,
    ];

    fn descending_by_default(self) -> bool { matches!(self, Self::Reward) }
}

/// How the player wants the quest list shown. Lives for the session.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuestView {
    /// Newest criterion first; the others break ties. Empty means the
    /// server's order. The bool is "descending".
    pub sort: Vec<(SortKey, bool)>,
    pub search: String,
    /// The quest opened in the panel.
    pub selected: Option<QuestId>,
    /// The quest last picked on the map.
    pub focus: Option<Focus>,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Focus {
    pub id: QuestId,
    /// Client time of the click, for the highlight.
    pub since: f64,
    /// The panel already scrolled to it; it does so only once.
    pub scrolled: bool,
}

/// Opacity of the highlight behind a quest focused from the map.
pub const HIGHLIGHT_ALPHA: f32 = 0.25;
pub const HIGHLIGHT_SECS: f64 = 3.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Toggle(QuestId),
    SetTracked(Vec<QuestId>, bool),
    /// `None` is "Default": clears the chain.
    Sort(Option<SortKey>),
    FlipDirection,
    Search(String),
    /// Clicking a row: opens it, or closes it if already open.
    Select(QuestId),
    /// Clicking a quest on the map: opens it, clears the search so it shows,
    /// and asks the panel to scroll to it. The `f64` is the client time.
    Focus(QuestId, f64),
    FocusScrolled,
    /// The player gave up the quest (#11); the server is told separately.
    Abandon(QuestId),
}

impl QuestView {
    pub fn primary(&self) -> Option<(SortKey, bool)> { self.sort.first().copied() }
}

pub fn apply(change: Change, view: &mut QuestView, tracking: &mut QuestTracking) {
    match change {
        Change::Toggle(id) => tracking.toggle(id),
        Change::SetTracked(ids, tracked) => {
            ids.into_iter().for_each(|id| tracking.set(id, tracked))
        },
        Change::Sort(None) => view.sort.clear(),
        Change::Sort(Some(key)) => {
            let descending = view
                .sort
                .iter()
                .find(|(k, _)| *k == key)
                .map_or(key.descending_by_default(), |(_, d)| *d);
            view.sort.retain(|(k, _)| *k != key);
            view.sort.insert(0, (key, descending));
        },
        Change::FlipDirection => {
            if let Some((_, descending)) = view.sort.first_mut() {
                *descending = !*descending;
            }
        },
        Change::Search(text) => view.search = text,
        Change::Select(id) => view.selected = (view.selected != Some(id)).then_some(id),
        Change::Focus(id, now) => {
            view.selected = Some(id);
            view.search.clear();
            view.focus = Some(Focus {
                id,
                since: now,
                scrolled: false,
            });
        },
        Change::FocusScrolled => {
            if let Some(focus) = &mut view.focus {
                focus.scrolled = true;
            }
        },
        Change::Abandon(id) => {
            if view.selected == Some(id) {
                view.selected = None;
            }
            if view.focus.is_some_and(|f| f.id == id) {
                view.focus = None;
            }
        },
    }
}

/// Chat command that gives up the quest `id` on the server (#11).
pub fn abandon_command(id: QuestId) -> (String, Vec<String>) {
    (ServerChatCommand::QuestAbandon.keyword().to_string(), vec![
        id.0.to_string(),
    ])
}

/// Value a quest is sorted by; `None` when the quest lacks it.
pub fn sort_value(
    quest: &QuestSummary,
    key: SortKey,
    now: Time,
    player: Option<Vec2<f32>>,
    held: &[QuestItem],
) -> Option<f64> {
    match key {
        SortKey::Reward => quest.reward.map(|(_, amount)| amount as f64),
        SortKey::Time => quest.deadline.map(|d| d.0 - now.0),
        SortKey::Distance => quest
            .focus(held)
            .zip(player)
            .map(|(f, p)| f.as_::<f32>().distance(p) as f64),
        // Slay, escort, message, then deliveries grouped by item.
        SortKey::Kind => Some(match &quest.kind {
            QuestSummaryKind::Slay { .. } => 0.0,
            QuestSummaryKind::Escort { .. } => 1.0,
            QuestSummaryKind::Courier { task, .. } => match task {
                CourierTask::Message => 2.0,
                CourierTask::Deliver(item) | CourierTask::Fetch(item) => match item {
                    QuestItem::GnarlingCarving => 3.0,
                    QuestItem::LegoomLeaf => 4.0,
                },
            },
        }),
        SortKey::Status => Some(match quest.status {
            QuestStatus::ReadyToClaim => 0.0,
            QuestStatus::Active => 1.0,
        }),
    }
}

/// Quests matching the search, in the chosen order. `text_of` gives the
/// searchable text as shown on screen; `value_of` gives sort values.
pub fn visible<'a>(
    log: &'a [QuestSummary],
    view: &QuestView,
    text_of: impl Fn(&QuestSummary) -> String,
    value_of: impl Fn(&QuestSummary, SortKey) -> Option<f64>,
) -> Vec<&'a QuestSummary> {
    let search = view.search.trim().to_lowercase();
    let mut shown = log
        .iter()
        .filter(|q| search.is_empty() || text_of(q).to_lowercase().contains(&search))
        .collect::<Vec<_>>();
    if view.sort.is_empty() {
        return shown;
    }
    shown.sort_by(|a, b| {
        view.sort
            .iter()
            .map(
                |&(key, descending)| match (value_of(a, key), value_of(b, key)) {
                    (Some(x), Some(y)) if descending => y.total_cmp(&x),
                    (Some(x), Some(y)) => x.total_cmp(&y),
                    // Missing values go last whatever the direction.
                    (x, y) => y.is_some().cmp(&x.is_some()),
                },
            )
            .find(|o| o.is_ne())
            .unwrap_or(a.id.0.cmp(&b.id.0))
    });
    shown
}

/// The select-all checkbox shows checked only when every visible quest is
/// tracked.
pub fn all_tracked(visible: &[&QuestSummary], tracking: &QuestTracking) -> bool {
    !visible.is_empty() && visible.iter().all(|q| tracking.is_tracked(q.id))
}

/// What clicking the select-all checkbox does to the visible quests.
pub fn select_all(visible: &[&QuestSummary], tracking: &QuestTracking) -> Change {
    Change::SetTracked(
        visible.iter().map(|q| q.id).collect(),
        !all_tracked(visible, tracking),
    )
}

/// Fades linearly from `HIGHLIGHT_ALPHA` to nothing over `HIGHLIGHT_SECS`.
pub fn highlight_alpha(since: f64, now: f64) -> f32 {
    let left = 1.0 - (now - since) / HIGHLIGHT_SECS;
    HIGHLIGHT_ALPHA * left.clamp(0.0, 1.0) as f32
}

/// Scroll that brings a row's centre to the list's centre. conrod's y grows
/// upwards and a positive scroll raises the content.
pub fn scroll_to_center(row_y: f64, list_y: f64) -> f64 { list_y - row_y }

#[cfg(test)] mod tests;
