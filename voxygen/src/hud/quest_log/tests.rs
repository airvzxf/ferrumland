use super::*;
use common::{
    map::MarkerFlags,
    quest_log::{QuestPoint, QuestPointKind, QuestStatus, QuestSummaryKind},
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
    assert_eq!(tracked_markers(&log, &t).len(), 2);
    t.toggle(QuestId(1));
    let markers = tracked_markers(&log, &t);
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
        recipient_name: None,
        destination: None,
    };
    assert_eq!(QuestIcon::of(&q), QuestIcon::Courier);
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
    let icons = tracked_markers(&log, &QuestTracking::default())
        .into_iter()
        .map(|(_, icon)| icon)
        .collect::<Vec<_>>();
    assert_eq!(icons, [QuestIcon::Slay, QuestIcon::Slay, QuestIcon::Claim]);
}
