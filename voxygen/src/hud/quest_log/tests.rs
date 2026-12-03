use super::*;
use common::{
    map::MarkerFlags,
    quest_log::{
        CourierTask, QuestItem, QuestPoint, QuestPointKind, QuestStatus, QuestSummaryKind,
    },
};

fn quest(id: u64, status: QuestStatus, points: Vec<QuestPoint>) -> QuestSummary {
    QuestSummary {
        id: QuestId(id),
        kind: QuestSummaryKind::Slay { target: None },
        giver_name: Some("Juan".to_string()),
        reward: None,
        deadline: None,
        status,
        points,
    }
}

fn at(x: i32) -> QuestPoint {
    QuestPoint {
        kind: QuestPointKind::Target,
        wpos: Vec2::new(x, 0),
        actor: None,
    }
}

fn extra(marker: Marker) -> ExtraMarker {
    ExtraMarker {
        recv_pos: Vec2::zero(),
        marker,
    }
}

fn key(content: &Content) -> &str {
    match content {
        Content::Localized { key, .. } => key,
        other => panic!("expected Content::Localized, got {other:?}"),
    }
}

// Tracking

#[test]
fn quests_are_tracked_by_default() {
    assert!(QuestTracking::default().is_tracked(QuestId(1)));
}

#[test]
fn toggle_hides_then_shows_again() {
    let mut t = QuestTracking::default();
    t.toggle(QuestId(1));
    assert!(!t.is_tracked(QuestId(1)));
    assert!(t.is_tracked(QuestId(2)), "other quests are unaffected");
    t.toggle(QuestId(1));
    assert!(t.is_tracked(QuestId(1)));
}

#[test]
fn forgetting_finished_quests_keeps_the_rest() {
    let mut t = QuestTracking::default();
    t.toggle(QuestId(1));
    t.toggle(QuestId(2));
    t.forget_missing(&[quest(2, QuestStatus::Active, vec![])]);
    // Quest 1 left the log: if an id ever came back it would be tracked.
    assert!(t.is_tracked(QuestId(1)));
    assert!(!t.is_tracked(QuestId(2)));
}

#[test]
fn only_tracked_quests_produce_markers() {
    let log = vec![
        quest(1, QuestStatus::Active, vec![at(100)]),
        quest(2, QuestStatus::Active, vec![at(200)]),
    ];
    let mut t = QuestTracking::default();
    assert_eq!(tracked_markers(&log, &t, &[]).len(), 2);
    t.toggle(QuestId(1));
    let markers = tracked_markers(&log, &t, &[]);
    assert_eq!(markers.len(), 1);
    assert_eq!(markers[0].0.wpos, Vec2::new(200.0, 0.0));
    assert!(markers[0].0.flags.contains(MarkerFlags::IS_QUEST));
}

// Stale upstream markers

#[test]
fn older_copy_of_a_quest_marker_is_removed() {
    let log = vec![quest(1, QuestStatus::Active, vec![at(100)])];
    let mut extras = vec![
        // An older copy of the same marker (same id, old position).
        extra(Marker::at(Vec2::new(5.0, 5.0)).with_id((QuestId(1), QuestPointKind::Target))),
        // Unrelated marker: must stay.
        extra(Marker::at(Vec2::new(1.0, 1.0)).with_id((QuestId(99), QuestPointKind::Target))),
    ];
    remove_superseded_markers(&mut extras, &log);
    assert_eq!(extras.len(), 1);
    assert_eq!(extras[0].marker.wpos, Vec2::new(1.0, 1.0));
}

#[test]
fn upstream_recipient_marker_is_removed_before_the_item_is_found() {
    // Upstream dialogue drops a plain character marker on the recipient.
    // It must go even while our own recipient marker is hidden.
    let recipient = common::rtsim::ActorId::default();
    let mut q = courier(1, CourierTask::Deliver(QuestItem::LegoomLeaf));
    q.points[1].actor = Some(recipient);
    let mut extras = vec![extra(
        Marker::at(Vec2::new(500.0, 0.0))
            .with_id(recipient)
            .with_kind(common::map::MarkerKind::Character),
    )];
    remove_superseded_markers(&mut extras, &[q]);
    assert!(extras.is_empty());
}

#[test]
fn markers_without_id_are_never_removed() {
    let log = vec![quest(1, QuestStatus::Active, vec![at(100)])];
    let mut extras = vec![extra(Marker::at(Vec2::new(100.0, 0.0)))];
    remove_superseded_markers(&mut extras, &log);
    assert_eq!(extras.len(), 1);
}

// Notifications

#[test]
fn no_change_no_notification() {
    assert!(notifications(&QuestLogDiff::default()).is_empty());
}

#[test]
fn one_line_per_change_in_a_fixed_order() {
    let diff = QuestLogDiff {
        started: vec![quest(1, QuestStatus::Active, vec![])],
        ended: vec![quest(2, QuestStatus::Active, vec![])],
        ready_to_claim: vec![quest(3, QuestStatus::ReadyToClaim, vec![])],
    };
    let keys = notifications(&diff)
        .iter()
        .map(|c| key(c).to_string())
        .collect::<Vec<_>>();
    assert_eq!(keys, [
        "quest-log-started",
        "quest-log-ready",
        "quest-log-ended"
    ]);
}

#[test]
fn notification_carries_the_quest_title() {
    let lines = notifications(&QuestLogDiff {
        started: vec![quest(1, QuestStatus::Active, vec![])],
        ..Default::default()
    });
    match &lines[0] {
        Content::Localized { args, .. } => match args.get("title") {
            Some(common_i18n::LocalizationArg::Content(title)) => {
                assert_eq!(key(title), "quest-title-slay")
            },
            other => panic!("missing title arg: {other:?}"),
        },
        other => panic!("unexpected content {other:?}"),
    }
}

// Centre the map

#[test]
fn centring_on_the_player_needs_no_drag() {
    assert_eq!(
        drag_to_center(Vec2::new(320.0, 640.0), Vec2::new(320, 640)),
        Vec2::zero()
    );
}

#[test]
fn drag_is_measured_in_chunks_towards_the_player() {
    // Target two chunks east and one chunk south of the player.
    assert_eq!(
        drag_to_center(Vec2::new(0.0, 0.0), Vec2::new(64, -32)),
        Vec2::new(-2.0, 1.0)
    );
}

#[test]
fn map_centre_lands_on_the_target() {
    // Same formula map.rs uses to turn a click into a world position;
    // the centre of the map is the click at (0, 0).
    use common::terrain::CoordinateConversions;
    let player = Vec2::new(1000.0_f32, 2000.0);
    let target = Vec2::new(1234, 1789);
    let drag = drag_to_center(player, target);
    let click = Vec2::<f64>::zero();
    let zoom = 3.0;
    let wpos = (click / zoom - drag).as_::<f32>().cpos_to_wpos() + player;
    assert!(
        (wpos - target.as_::<f32>())
            .map(f32::abs)
            .reduce_partial_max()
            < 0.01
    );
}

// Quest icons

#[test]
fn icon_follows_the_quest_kind() {
    let mut q = quest(1, QuestStatus::Active, vec![]);
    assert_eq!(QuestIcon::of(&q), QuestIcon::Slay);
    q.kind = QuestSummaryKind::Escort { destination: None };
    assert_eq!(QuestIcon::of(&q), QuestIcon::Escort);
    q.kind = QuestSummaryKind::Courier {
        task: CourierTask::Message,
        recipient_name: None,
        destination: None,
    };
    assert_eq!(QuestIcon::of(&q), QuestIcon::Message);
}

fn courier(id: u64, task: CourierTask) -> QuestSummary {
    let mut q = quest(id, QuestStatus::Active, vec![
        QuestPoint {
            kind: QuestPointKind::Spot,
            wpos: Vec2::new(30, 0),
            actor: None,
        },
        QuestPoint {
            kind: QuestPointKind::Recipient,
            wpos: Vec2::new(500, 0),
            actor: None,
        },
    ]);
    q.kind = QuestSummaryKind::Courier {
        task,
        recipient_name: None,
        destination: None,
    };
    q
}

#[test]
fn deliveries_and_fetches_show_the_item_they_need() {
    let leaf = QuestItem::LegoomLeaf;
    assert_eq!(
        QuestIcon::of(&courier(1, CourierTask::Deliver(leaf))),
        QuestIcon::Item(leaf)
    );
    assert_eq!(
        QuestIcon::of(&courier(1, CourierTask::Fetch(leaf))),
        QuestIcon::Item(leaf)
    );
}

#[test]
fn map_markers_follow_the_delivery_phase() {
    let log = vec![courier(1, CourierTask::Deliver(QuestItem::GnarlingCarving))];
    let tracking = QuestTracking::default();
    let finding = tracked_markers(&log, &tracking, &[]);
    assert_eq!(finding.len(), 1);
    assert_eq!(finding[0].0.wpos, Vec2::new(30.0, 0.0));
    let taking = tracked_markers(&log, &tracking, &[QuestItem::GnarlingCarving]);
    assert_eq!(taking.len(), 2);
    assert_eq!(taking[0].0.wpos, Vec2::new(500.0, 0.0));
    assert_eq!(taking[1].0.wpos, Vec2::new(30.0, 0.0));
}

#[test]
fn spot_and_recipient_get_different_icons() {
    let carving = QuestItem::GnarlingCarving;
    let log = vec![courier(1, CourierTask::Deliver(carving))];
    let icons = tracked_markers(&log, &QuestTracking::default(), &[carving])
        .into_iter()
        .map(|(_, icon, _)| icon)
        .collect::<Vec<_>>();
    assert_eq!(icons, [QuestIcon::Item(carving), QuestIcon::Spot(carving)]);
}

#[test]
fn quests_sharing_a_spot_draw_it_once() {
    let carving = QuestItem::GnarlingCarving;
    let log = vec![
        courier(1, CourierTask::Deliver(carving)),
        courier(2, CourierTask::Fetch(carving)),
    ];
    let markers = tracked_markers(&log, &QuestTracking::default(), &[]);
    assert_eq!(markers.len(), 1);
    assert_eq!(markers[0].1, QuestIcon::Spot(carving));
}

#[test]
fn escortee_and_destination_get_different_icons() {
    let mut q = quest(1, QuestStatus::Active, vec![
        QuestPoint {
            kind: QuestPointKind::Escortee,
            wpos: Vec2::new(10, 0),
            actor: None,
        },
        QuestPoint {
            kind: QuestPointKind::Destination,
            wpos: Vec2::new(900, 0),
            actor: None,
        },
    ]);
    q.kind = QuestSummaryKind::Escort { destination: None };
    let icons = tracked_markers(&[q], &QuestTracking::default(), &[])
        .into_iter()
        .map(|(_, icon, _)| icon)
        .collect::<Vec<_>>();
    assert_eq!(icons, [QuestIcon::Escort, QuestIcon::Destination]);
}

// Panel lines

fn styles(lines: &[(LineStyle, Content)]) -> Vec<LineStyle> {
    lines.iter().map(|(s, _)| *s).collect()
}

fn rich(id: u64) -> QuestSummary {
    let mut q = quest(id, QuestStatus::Active, vec![]);
    q.reward = Some((common::rtsim::ItemResource::Coin, 1296));
    q.deadline = Some(common::resources::Time(3600.0));
    q
}

#[test]
fn facts_show_reward_time_and_distance_in_that_order() {
    let lines = facts(&rich(1), common::resources::Time(0.0), Some(5300.0), false);
    assert_eq!(styles(&lines), [
        LineStyle::Reward,
        LineStyle::Time,
        LineStyle::Distance
    ]);
    assert_eq!(lines[2].1, Content::Plain("5.3 km".to_string()));
}

#[test]
fn facts_skip_what_the_quest_does_not_have() {
    let q = quest(1, QuestStatus::Active, vec![]);
    assert!(facts(&q, common::resources::Time(0.0), None, false).is_empty());
}

#[test]
fn a_thief_sees_the_halved_reward() {
    let lines = facts(&rich(1), common::resources::Time(0.0), None, true);
    assert_eq!(lines[0].0, LineStyle::Reward);
    let Content::Localized { key, args, .. } = &lines[0].1 else {
        panic!("not localized: {:?}", lines[0].1);
    };
    assert_eq!(key, "quest-fact-reward-thief");
    assert_eq!(format!("{:?}", args.get("amount")), "Some(Nat(648))");
}

#[test]
fn an_expired_quest_says_so() {
    let lines = facts(&rich(1), common::resources::Time(4000.0), None, false);
    assert_eq!(styles(&lines), [LineStyle::Reward, LineStyle::Expired]);
}

#[test]
fn details_go_giver_status_description_phase() {
    let carving = QuestItem::GnarlingCarving;
    let mut q = courier(1, CourierTask::Deliver(carving));
    q.giver_name = Some("Ana".to_string());
    assert_eq!(styles(&details(&q, &[carving])), [
        LineStyle::Giver,
        LineStyle::Status,
        LineStyle::Description,
        LineStyle::Phase
    ]);
    // Without the item there is no phase line.
    assert_eq!(styles(&details(&q, &[])), [
        LineStyle::Giver,
        LineStyle::Status,
        LineStyle::Description
    ]);
}

#[test]
fn ready_to_claim_status_has_its_own_style() {
    let q = quest(1, QuestStatus::ReadyToClaim, vec![]);
    assert_eq!(styles(&details(&q, &[]))[1], LineStyle::Ready);
}

// Tracker placement

#[test]
fn tracker_sits_below_the_open_minimap() {
    // Minimap frame: 190 high at scale 1, top-right at the given margins.
    assert_eq!(tracker_margins(Vec2::new(10.0, 20.0), 1.5, true), [
        20.0 + 190.0 * 1.5 + 6.0,
        10.0
    ]);
}

#[test]
fn tracker_sits_below_the_closed_minimap() {
    assert_eq!(tracker_margins(Vec2::new(10.0, 20.0), 1.0, false), [
        20.0 + 18.0 + 6.0,
        10.0
    ]);
}

#[test]
fn unset_minimap_scale_falls_back_like_the_minimap() {
    assert_eq!(
        tracker_margins(Vec2::zero(), 0.0, true),
        tracker_margins(Vec2::zero(), 1.5, true)
    );
}

#[test]
fn tracker_distance_follows_the_delivery_phase() {
    let log = vec![courier(1, CourierTask::Fetch(QuestItem::LegoomLeaf))];
    let t = tracker(
        &log,
        &QuestTracking::default(),
        &[QuestItem::LegoomLeaf],
        Vec2::zero(),
        0.0,
        TRACKER_DEFAULT_ROWS,
    );
    assert_eq!(t.rows[0].distance, Some(500.0));
}

#[test]
fn ready_to_claim_wins_over_the_kind() {
    let q = quest(1, QuestStatus::ReadyToClaim, vec![]);
    assert_eq!(QuestIcon::of(&q), QuestIcon::Claim);
}

#[test]
fn every_marker_carries_its_quest_icon() {
    let log = vec![
        quest(1, QuestStatus::Active, vec![at(100), at(150)]),
        quest(2, QuestStatus::ReadyToClaim, vec![at(200)]),
    ];
    let icons = tracked_markers(&log, &QuestTracking::default(), &[])
        .into_iter()
        .map(|(_, icon, _)| icon)
        .collect::<Vec<_>>();
    assert_eq!(icons, [QuestIcon::Slay, QuestIcon::Slay, QuestIcon::Claim]);
}

// HUD tracker

/// Same as `InterfaceSettings::default().quest_tracker_rows`.
const TRACKER_DEFAULT_ROWS: usize = 5;

fn quest_at(id: u64, x: i32, y: i32) -> QuestSummary {
    quest(id, QuestStatus::Active, vec![QuestPoint {
        kind: QuestPointKind::Target,
        wpos: Vec2::new(x, y),
        actor: None,
    }])
}

fn ids(t: &Tracker) -> Vec<u64> { t.rows.iter().map(|r| r.quest.id.0).collect() }

#[test]
fn tracker_lists_nearest_first() {
    let log = vec![
        quest_at(1, 300, 0),
        quest_at(2, 100, 0),
        quest_at(3, 0, 200),
    ];
    let t = tracker(
        &log,
        &QuestTracking::default(),
        &[],
        Vec2::zero(),
        0.0,
        TRACKER_DEFAULT_ROWS,
    );
    assert_eq!(ids(&t), [2, 3, 1]);
    assert_eq!(t.rows[0].distance, Some(100.0));
    assert_eq!(t.more, 0);
}

#[test]
fn quests_without_a_point_go_last_and_ties_keep_id_order() {
    let log = vec![
        quest(9, QuestStatus::Active, vec![]),
        quest_at(5, 50, 0),
        quest_at(4, 0, 50),
    ];
    let t = tracker(
        &log,
        &QuestTracking::default(),
        &[],
        Vec2::zero(),
        0.0,
        TRACKER_DEFAULT_ROWS,
    );
    assert_eq!(ids(&t), [4, 5, 9]);
    assert_eq!(t.rows[2].distance, None);
    assert_eq!(t.rows[2].direction, None);
}

#[test]
fn tracker_shows_five_and_counts_the_rest() {
    let log = (1..=8)
        .map(|i| quest_at(i, i as i32 * 10, 0))
        .collect::<Vec<_>>();
    let t = tracker(
        &log,
        &QuestTracking::default(),
        &[],
        Vec2::zero(),
        0.0,
        TRACKER_DEFAULT_ROWS,
    );
    assert_eq!(ids(&t), [1, 2, 3, 4, 5]);
    assert_eq!(t.more, 3);
}

#[test]
fn tracker_shows_as_many_rows_as_configured() {
    let log = (1..=8)
        .map(|i| quest_at(i, i as i32 * 10, 0))
        .collect::<Vec<_>>();
    let t = tracker(&log, &QuestTracking::default(), &[], Vec2::zero(), 0.0, 2);
    assert_eq!(ids(&t), [1, 2]);
    assert_eq!(t.more, 6);
}

#[test]
fn untracked_quests_stay_out_of_the_tracker() {
    let log = vec![quest_at(1, 10, 0), quest_at(2, 20, 0)];
    let mut tracking = QuestTracking::default();
    tracking.toggle(QuestId(1));
    let t = tracker(
        &log,
        &tracking,
        &[],
        Vec2::zero(),
        0.0,
        TRACKER_DEFAULT_ROWS,
    );
    assert_eq!(ids(&t), [2]);
    assert_eq!(t.more, 0);
}

#[test]
fn nothing_tracked_means_an_empty_tracker() {
    let t = tracker(
        &[],
        &QuestTracking::default(),
        &[],
        Vec2::zero(),
        0.0,
        TRACKER_DEFAULT_ROWS,
    );
    assert!(t.rows.is_empty());
    assert_eq!(t.more, 0);
}

#[test]
fn tracker_row_carries_the_quest_icon() {
    let mut log = vec![quest_at(1, 10, 0)];
    log[0].status = QuestStatus::ReadyToClaim;
    let t = tracker(
        &log,
        &QuestTracking::default(),
        &[],
        Vec2::zero(),
        0.0,
        TRACKER_DEFAULT_ROWS,
    );
    assert_eq!(t.rows[0].icon, QuestIcon::Claim);
}

fn assert_close(a: Vec2<f32>, b: Vec2<f32>) {
    assert!((a - b).magnitude() < 1e-4, "{a:?} != {b:?}");
}

#[test]
fn target_straight_ahead_of_the_camera_points_up() {
    for yaw in [0.0_f32, 0.7, 2.0, -1.3] {
        // Camera::forward_xy for this yaw.
        let forward = Vec2::new(yaw.sin(), yaw.cos());
        let player = Vec2::new(500.0, -200.0);
        let dir = screen_direction(player, player + forward * 80.0, yaw).unwrap();
        assert_close(dir, Vec2::new(0.0, 1.0));
    }
}

#[test]
fn target_to_the_camera_right_points_right() {
    let yaw = 0.9_f32;
    // Camera::right_xy for this yaw.
    let right = Vec2::new(yaw.cos(), -yaw.sin());
    let dir = screen_direction(Vec2::zero(), right * 30.0, yaw).unwrap();
    assert_close(dir, Vec2::new(1.0, 0.0));
}

#[test]
fn standing_on_the_target_has_no_direction() {
    let p = Vec2::new(10.0, 10.0);
    assert_eq!(screen_direction(p, p + Vec2::new(0.3, 0.2), 1.0), None);
}

#[test]
fn distance_is_metres_below_a_kilometre() {
    assert_eq!(distance_text(0.4), "0 m");
    assert_eq!(distance_text(85.4), "85 m");
    assert_eq!(distance_text(999.4), "999 m");
}

#[test]
fn distance_switches_to_kilometres() {
    assert_eq!(distance_text(999.6), "1.0 km");
    assert_eq!(distance_text(1000.0), "1.0 km");
    assert_eq!(distance_text(12345.0), "12.3 km");
}

#[test]
fn arrow_tip_points_along_the_direction() {
    let c = Vec2::new(100.0, 50.0);
    let [tip, right, notch, left] = arrow_points(c, Vec2::new(1.0, 0.0), 6.0);
    assert_eq!(tip, [106.0, 50.0]);
    // Corners sit behind the centre, mirrored across the arrow's axis.
    assert!(right[0] < c.x && left[0] < c.x);
    assert!((right[1] - c.y + (left[1] - c.y)).abs() < 1e-9);
    assert!(right[1] < c.y, "right corner is clockwise from the tip");
    assert!(notch[0] < c.x && notch[0] > right[0]);
}

// Marker size on the world map

#[test]
fn quest_icons_follow_the_zoom_between_the_limits() {
    assert!((marker_size(1.5) - 14.4).abs() < 1e-4);
}

#[test]
fn quest_icons_never_shrink_below_the_minimum() {
    assert_eq!(marker_size(0.1), MARKER_MIN);
}

#[test]
fn quest_icons_stop_growing_at_the_maximum() {
    assert_eq!(marker_size(16.0), MARKER_MAX);
}

#[test]
fn zooming_in_separates_two_nearby_quests() {
    // A chunk is `zoom` pixels wide on the map.
    let (chunks, zoom) = (3.0, 16.0);
    let gap = chunks * zoom as f32;
    assert_eq!(gap, 48.0);
    assert!(
        gap > marker_size(zoom),
        "two icons 3 chunks apart don't overlap"
    );
}

#[test]
fn asked_about_character_marker_stops_growing_at_the_maximum() {
    let marker = Marker::at(Vec2::zero())
        .with_kind(common::map::MarkerKind::Character)
        .with_quest_flag(true);
    assert_eq!(map_icon_size(&marker, 16.0), MARKER_MAX);
}

#[test]
fn asked_about_character_marker_never_shrinks_below_the_minimum() {
    let marker = Marker::at(Vec2::zero())
        .with_kind(common::map::MarkerKind::Character)
        .with_quest_flag(true);
    assert_eq!(map_icon_size(&marker, 0.1), MARKER_MIN);
}

#[test]
fn courier_target_marker_without_quest_flag_is_capped_too() {
    // Courier quests hand out character markers without the quest flag.
    let marker = Marker::at(Vec2::zero()).with_kind(common::map::MarkerKind::Character);
    assert_eq!(map_icon_size(&marker, 16.0), MARKER_MAX);
}

fn quest_giver() -> Marker {
    let mut marker = Marker::at(Vec2::zero());
    marker
        .flags
        .insert(common::map::MarkerFlags::IS_QUEST_GIVER);
    marker
}

#[test]
fn quest_giver_marker_stops_growing_at_the_maximum() {
    assert_eq!(map_icon_size(&quest_giver(), 16.0), MARKER_MAX);
}

#[test]
fn quest_giver_marker_never_shrinks_below_the_minimum() {
    assert_eq!(map_icon_size(&quest_giver(), 0.1), MARKER_MIN);
}

#[test]
fn quest_givers_are_smaller_than_other_minimap_icons() {
    assert_eq!(minimap_icon_size(&quest_giver()), MINIMAP_GIVER_SIZE);
    const { assert!(MINIMAP_GIVER_SIZE < MINIMAP_ICON_SIZE) };
}

#[test]
fn pursuer_markers_are_sized_like_quest_givers() {
    let mut marker = Marker::at(Vec2::zero());
    marker.flags.insert(common::map::MarkerFlags::IS_PURSUER);
    assert_eq!(map_icon_size(&marker, 16.0), MARKER_MAX);
    assert_eq!(minimap_icon_size(&marker), MINIMAP_GIVER_SIZE);
}

#[test]
fn other_minimap_icons_keep_their_size() {
    let town = Marker::at(Vec2::zero()).with_kind(common::map::MarkerKind::Town);
    assert_eq!(minimap_icon_size(&town), MINIMAP_ICON_SIZE);
    assert_eq!(
        minimap_icon_size(&Marker::at(Vec2::zero()).with_quest_flag(true)),
        MINIMAP_ICON_SIZE
    );
}

#[test]
fn site_icons_keep_growing_with_the_zoom() {
    let town = Marker::at(Vec2::zero()).with_kind(common::map::MarkerKind::Town);
    assert!((map_icon_size(&town, 16.0) - 153.6).abs() < 1e-3);
}

// Clicking a marker

#[test]
fn every_marker_carries_its_quest_id() {
    let log = vec![
        quest(1, QuestStatus::Active, vec![at(100)]),
        quest(2, QuestStatus::Active, vec![at(200), at(300)]),
    ];
    let ids = tracked_markers(&log, &QuestTracking::default(), &[])
        .into_iter()
        .map(|(.., id)| id.0)
        .collect::<Vec<_>>();
    assert_eq!(ids, [1, 2, 2]);
}

#[test]
fn a_press_and_release_in_place_is_a_click() {
    assert!(is_click([10.0, 10.0], [10.0, 10.0]));
    assert!(
        is_click([10.0, 10.0], [12.0, 11.0]),
        "a shaky hand still clicks"
    );
}

#[test]
fn dragging_the_map_from_an_icon_is_not_a_click() {
    assert!(!is_click([10.0, 10.0], [30.0, 10.0]));
    assert!(!is_click([10.0, 10.0], [10.0, 10.0 + CLICK_SLOP + 0.1]));
}
