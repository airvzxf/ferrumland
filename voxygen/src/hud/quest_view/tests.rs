use super::*;
use common::{
    quest_log::{QuestPoint, QuestPointKind, QuestStatus, QuestSummaryKind},
    rtsim::ItemResource,
};

fn quest(id: u64, reward: Option<u32>, deadline: Option<f64>, x: Option<i32>) -> QuestSummary {
    QuestSummary {
        id: QuestId(id),
        kind: QuestSummaryKind::Slay { target: None },
        giver_name: Some(format!("Giver{id}")),
        reward: reward.map(|r| (ItemResource::Coin, r)),
        deadline: deadline.map(Time),
        status: QuestStatus::Active,
        points: x
            .map(|x| QuestPoint {
                kind: QuestPointKind::Target,
                wpos: Vec2::new(x, 0),
                actor: None,
            })
            .into_iter()
            .collect(),
    }
}

fn values(q: &QuestSummary, key: SortKey) -> Option<f64> {
    sort_value(q, key, Time(0.0), Some(Vec2::zero()), &[])
}

fn order(log: &[QuestSummary], view: &QuestView) -> Vec<u64> {
    visible(
        log,
        view,
        |q| q.giver_name.clone().unwrap_or_default(),
        values,
    )
    .iter()
    .map(|q| q.id.0)
    .collect()
}

fn sorted_by(keys: &[SortKey]) -> QuestView {
    let mut view = QuestView::default();
    let mut tracking = QuestTracking::default();
    for key in keys {
        apply(Change::Sort(Some(*key)), &mut view, &mut tracking);
    }
    view
}

// Sort values

#[test]
fn sort_values_are_coins_seconds_left_and_blocks() {
    let q = quest(1, Some(300), Some(120.0), Some(50));
    assert_eq!(values(&q, SortKey::Reward), Some(300.0));
    assert_eq!(values(&q, SortKey::Time), Some(120.0));
    assert_eq!(values(&q, SortKey::Distance), Some(50.0));
}

#[test]
fn missing_data_has_no_sort_value() {
    let q = quest(1, None, None, None);
    for key in [SortKey::Reward, SortKey::Time, SortKey::Distance] {
        assert_eq!(values(&q, key), None);
    }
    // Without a player position there is no distance either.
    let q = quest(1, None, None, Some(50));
    assert_eq!(
        sort_value(&q, SortKey::Distance, Time(0.0), None, &[]),
        None
    );
}

// Ordering

#[test]
fn default_keeps_the_server_order() {
    let log = vec![
        quest(3, Some(10), None, None),
        quest(1, Some(99), None, None),
    ];
    assert_eq!(order(&log, &QuestView::default()), [3, 1]);
}

#[test]
fn reward_sorts_highest_first() {
    let log = vec![
        quest(1, Some(200), None, None),
        quest(2, Some(900), None, None),
        quest(3, Some(500), None, None),
    ];
    assert_eq!(order(&log, &sorted_by(&[SortKey::Reward])), [2, 3, 1]);
}

#[test]
fn time_and_distance_sort_lowest_first() {
    let log = vec![
        quest(1, None, Some(300.0), Some(10)),
        quest(2, None, Some(100.0), Some(30)),
    ];
    assert_eq!(order(&log, &sorted_by(&[SortKey::Time])), [2, 1]);
    assert_eq!(order(&log, &sorted_by(&[SortKey::Distance])), [1, 2]);
}

#[test]
fn earlier_criteria_break_ties() {
    // Same distance for 1, 2 and 3: the earlier reward sort decides.
    let log = vec![
        quest(1, Some(200), None, Some(50)),
        quest(2, Some(900), None, Some(50)),
        quest(3, Some(500), None, Some(50)),
        quest(4, Some(999), None, Some(80)),
    ];
    let view = sorted_by(&[SortKey::Reward, SortKey::Distance]);
    assert_eq!(view.primary(), Some((SortKey::Distance, false)));
    assert_eq!(order(&log, &view), [2, 3, 1, 4]);
}

#[test]
fn full_ties_fall_back_to_id() {
    let log = vec![
        quest(7, Some(100), None, None),
        quest(2, Some(100), None, None),
    ];
    assert_eq!(order(&log, &sorted_by(&[SortKey::Reward])), [2, 7]);
}

#[test]
fn quests_without_the_value_go_last_either_way() {
    let log = vec![
        quest(1, None, None, None),
        quest(2, Some(100), None, None),
        quest(3, Some(500), None, None),
    ];
    let mut view = sorted_by(&[SortKey::Reward]);
    assert_eq!(order(&log, &view), [3, 2, 1]);
    apply(
        Change::FlipDirection,
        &mut view,
        &mut QuestTracking::default(),
    );
    assert_eq!(order(&log, &view), [2, 3, 1]);
}

// The sort chain

#[test]
fn choosing_default_clears_the_chain() {
    let mut view = sorted_by(&[SortKey::Reward, SortKey::Time]);
    apply(Change::Sort(None), &mut view, &mut QuestTracking::default());
    assert!(view.sort.is_empty());
}

#[test]
fn choosing_a_key_again_moves_it_first_and_keeps_its_direction() {
    let mut view = sorted_by(&[SortKey::Reward]);
    let mut tracking = QuestTracking::default();
    apply(Change::FlipDirection, &mut view, &mut tracking);
    apply(Change::Sort(Some(SortKey::Time)), &mut view, &mut tracking);
    apply(
        Change::Sort(Some(SortKey::Reward)),
        &mut view,
        &mut tracking,
    );
    assert_eq!(view.sort, [
        (SortKey::Reward, false),
        (SortKey::Time, false)
    ]);
}

#[test]
fn flipping_without_a_sort_does_nothing() {
    let mut view = QuestView::default();
    apply(
        Change::FlipDirection,
        &mut view,
        &mut QuestTracking::default(),
    );
    assert_eq!(view, QuestView::default());
}

// Search

#[test]
fn search_filters_by_shown_text_ignoring_case() {
    let log = vec![
        quest(1, None, None, None),
        quest(2, None, None, None),
        quest(12, None, None, None),
    ];
    let mut view = QuestView::default();
    apply(
        Change::Search("giVER1".to_string()),
        &mut view,
        &mut QuestTracking::default(),
    );
    assert_eq!(order(&log, &view), [1, 12]);
}

#[test]
fn blank_search_shows_everything() {
    let log = vec![quest(1, None, None, None), quest(2, None, None, None)];
    let mut view = QuestView::default();
    apply(
        Change::Search("   ".to_string()),
        &mut view,
        &mut QuestTracking::default(),
    );
    assert_eq!(order(&log, &view), [1, 2]);
}

// Select all

#[test]
fn select_all_tracks_every_visible_quest_unless_all_already_are() {
    let log = [quest(1, None, None, None), quest(2, None, None, None)];
    let shown = log.iter().collect::<Vec<_>>();
    let mut tracking = QuestTracking::default();
    let mut view = QuestView::default();
    assert!(all_tracked(&shown, &tracking));
    apply(select_all(&shown, &tracking), &mut view, &mut tracking);
    assert!(!tracking.is_tracked(QuestId(1)) && !tracking.is_tracked(QuestId(2)));
    assert!(!all_tracked(&shown, &tracking));
    apply(Change::Toggle(QuestId(2)), &mut view, &mut tracking);
    // Some tracked: clicking tracks the rest.
    apply(select_all(&shown, &tracking), &mut view, &mut tracking);
    assert!(all_tracked(&shown, &tracking));
}

#[test]
fn select_all_only_touches_visible_quests() {
    let log = [quest(1, None, None, None), quest(2, None, None, None)];
    let shown = vec![&log[0]];
    let mut tracking = QuestTracking::default();
    apply(
        select_all(&shown, &tracking),
        &mut QuestView::default(),
        &mut tracking,
    );
    assert!(!tracking.is_tracked(QuestId(1)));
    assert!(tracking.is_tracked(QuestId(2)));
}

#[test]
fn nothing_visible_is_never_all_tracked() {
    assert!(!all_tracked(&[], &QuestTracking::default()));
}

// Type and status

fn of_kind(id: u64, kind: QuestSummaryKind) -> QuestSummary {
    QuestSummary {
        kind,
        ..quest(id, None, None, None)
    }
}

fn courier(id: u64, task: common::quest_log::CourierTask) -> QuestSummary {
    of_kind(id, QuestSummaryKind::Courier {
        task,
        recipient_name: None,
        destination: None,
    })
}

#[test]
fn type_groups_each_kind_of_quest_apart() {
    use common::quest_log::{CourierTask::*, QuestItem::*};
    let log = vec![
        courier(1, Fetch(LegoomLeaf)),
        courier(2, Deliver(GnarlingCarving)),
        of_kind(3, QuestSummaryKind::Escort { destination: None }),
        courier(4, Message),
        quest(5, None, None, None),
        courier(6, Deliver(LegoomLeaf)),
        courier(7, Fetch(GnarlingCarving)),
    ];
    // Slay, escort, message, gnarling carving, legoom leaf; deliveries and
    // fetches of the same item share a group.
    assert_eq!(order(&log, &sorted_by(&[SortKey::Kind])), [
        5, 3, 4, 2, 7, 1, 6
    ]);
}

#[test]
fn status_puts_quests_ready_to_claim_first() {
    let mut ready = quest(2, None, None, None);
    ready.status = QuestStatus::ReadyToClaim;
    let log = vec![
        quest(1, None, None, None),
        ready,
        quest(3, None, None, None),
    ];
    assert_eq!(order(&log, &sorted_by(&[SortKey::Status])), [2, 1, 3]);
}

#[test]
fn type_and_status_chain_with_the_rest() {
    // Type first, then reward inside each type.
    let log = vec![
        quest(1, Some(100), None, None),
        of_kind(2, QuestSummaryKind::Escort { destination: None }),
        quest(3, Some(900), None, None),
    ];
    assert_eq!(
        order(&log, &sorted_by(&[SortKey::Reward, SortKey::Kind])),
        [3, 1, 2]
    );
}

// Focus from the map

fn after(changes: Vec<Change>) -> QuestView {
    let mut view = QuestView::default();
    let mut tracking = QuestTracking::default();
    changes
        .into_iter()
        .for_each(|c| apply(c, &mut view, &mut tracking));
    view
}

#[test]
fn clicking_a_row_opens_it() {
    assert_eq!(
        after(vec![Change::Select(QuestId(1))]).selected,
        Some(QuestId(1))
    );
}

#[test]
fn clicking_the_open_row_closes_it() {
    let view = after(vec![Change::Select(QuestId(1)), Change::Select(QuestId(1))]);
    assert_eq!(view.selected, None);
}

#[test]
fn clicking_another_row_switches_to_it() {
    let view = after(vec![Change::Select(QuestId(1)), Change::Select(QuestId(2))]);
    assert_eq!(view.selected, Some(QuestId(2)));
}

#[test]
fn focusing_from_the_map_opens_the_quest() {
    let view = after(vec![Change::Focus(QuestId(4), 10.0)]);
    assert_eq!(view.selected, Some(QuestId(4)));
    assert_eq!(
        view.focus,
        Some(Focus {
            id: QuestId(4),
            since: 10.0,
            scrolled: false,
        })
    );
}

#[test]
fn focusing_the_open_quest_keeps_it_open() {
    // Unlike the row, the map never closes a quest.
    let view = after(vec![
        Change::Select(QuestId(4)),
        Change::Focus(QuestId(4), 1.0),
    ]);
    assert_eq!(view.selected, Some(QuestId(4)));
}

#[test]
fn focusing_clears_the_search() {
    let view = after(vec![
        Change::Search("bandit".to_string()),
        Change::Focus(QuestId(4), 1.0),
    ]);
    assert_eq!(view.search, "");
}

#[test]
fn focusing_scrolls_only_once() {
    let view = after(vec![Change::Focus(QuestId(4), 1.0), Change::FocusScrolled]);
    assert!(view.focus.is_some_and(|f| f.scrolled));
    // Focusing again asks for a new scroll and restarts the highlight.
    let view = after(vec![
        Change::Focus(QuestId(4), 1.0),
        Change::FocusScrolled,
        Change::Focus(QuestId(4), 5.0),
    ]);
    assert_eq!(
        view.focus.map(|f| (f.scrolled, f.since)),
        Some((false, 5.0))
    );
}

#[test]
fn highlight_fades_out_in_three_seconds() {
    assert_eq!(highlight_alpha(10.0, 10.0), HIGHLIGHT_ALPHA);
    assert!((highlight_alpha(10.0, 11.5) - HIGHLIGHT_ALPHA / 2.0).abs() < 1e-6);
    assert_eq!(highlight_alpha(10.0, 13.0), 0.0);
    assert_eq!(highlight_alpha(10.0, 60.0), 0.0);
    // A clock that jumps back never makes it brighter than the start.
    assert_eq!(highlight_alpha(10.0, 9.0), HIGHLIGHT_ALPHA);
}

#[test]
fn centring_scrolls_a_row_below_the_middle_up() {
    // conrod's y grows upwards, and a positive scroll raises the content.
    assert_eq!(scroll_to_center(-120.0, 0.0), 120.0);
    assert_eq!(scroll_to_center(50.0, 10.0), -40.0);
    assert_eq!(scroll_to_center(10.0, 10.0), 0.0);
}

// Abandoning a quest (#11)

#[test]
fn abandoning_the_open_quest_closes_it() {
    let mut view = QuestView {
        selected: Some(QuestId(3)),
        focus: Some(Focus {
            id: QuestId(3),
            since: 1.0,
            scrolled: true,
        }),
        ..QuestView::default()
    };
    apply(
        Change::Abandon(QuestId(3)),
        &mut view,
        &mut QuestTracking::default(),
    );
    assert_eq!(view.selected, None);
    assert_eq!(view.focus, None);
}

#[test]
fn abandoning_another_quest_keeps_the_open_one() {
    let mut view = QuestView {
        selected: Some(QuestId(3)),
        ..QuestView::default()
    };
    apply(
        Change::Abandon(QuestId(4)),
        &mut view,
        &mut QuestTracking::default(),
    );
    assert_eq!(view.selected, Some(QuestId(3)));
}

#[test]
fn abandon_sends_the_server_command_with_the_quest_id() {
    assert_eq!(
        abandon_command(QuestId(7)),
        ("quest_abandon".to_string(), vec!["7".to_string()])
    );
}
