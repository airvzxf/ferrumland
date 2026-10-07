use super::*;
use crate::comp::quadruped_medium;
use common_i18n::LocalizationArg;

// Helpers

fn key(content: &Content) -> &str {
    match content {
        Content::Localized { key, .. } => key,
        other => panic!("expected Content::Localized, got {other:?}"),
    }
}

fn arg<'a>(content: &'a Content, name: &str) -> &'a LocalizationArg {
    match content {
        Content::Localized { args, .. } => args
            .get(name)
            .unwrap_or_else(|| panic!("missing arg `{name}` in {content:?}")),
        other => panic!("expected Content::Localized, got {other:?}"),
    }
}

fn arg_plain(content: &Content, name: &str) -> String {
    match arg(content, name) {
        LocalizationArg::Content(Content::Plain(s)) => s.clone(),
        other => panic!("arg `{name}` is not plain text: {other:?}"),
    }
}

fn arg_key<'a>(content: &'a Content, name: &str) -> &'a str {
    match arg(content, name) {
        LocalizationArg::Content(c) => key(c),
        other => panic!("arg `{name}` is not a Content: {other:?}"),
    }
}

fn arg_nat(content: &Content, name: &str) -> u64 {
    match arg(content, name) {
        LocalizationArg::Nat(n) => *n,
        other => panic!("arg `{name}` is not a number: {other:?}"),
    }
}

fn actor(n: u64) -> ActorId {
    use slotmap::KeyData;
    ActorId::from(KeyData::from_ffi((1 << 32) | n))
}

fn wolf() -> Body {
    Body::QuadrupedMedium(quadruped_medium::Body {
        species: quadruped_medium::Species::Wolf,
        body_type: quadruped_medium::BodyType::Female,
    })
}

fn slay(id: u64, status: QuestStatus) -> QuestSummary {
    QuestSummary {
        id: QuestId(id),
        kind: QuestSummaryKind::Slay {
            target: Some(wolf()),
        },
        giver_name: Some("Juan".to_string()),
        reward: Some((ItemResource::Coin, 1000)),
        deadline: Some(Time(3600.0)),
        status,
        points: vec![match status {
            QuestStatus::Active => QuestPoint {
                kind: QuestPointKind::Target,
                wpos: Vec2::new(100, 200),
                actor: Some(actor(7)),
            },
            QuestStatus::ReadyToClaim => QuestPoint {
                kind: QuestPointKind::Giver,
                wpos: Vec2::new(10, 20),
                actor: Some(actor(3)),
            },
        }],
    }
}

fn escort(id: u64) -> QuestSummary {
    QuestSummary {
        id: QuestId(id),
        kind: QuestSummaryKind::Escort {
            destination: Some("Bosque Alto".to_string()),
        },
        giver_name: Some("Ana".to_string()),
        reward: None,
        deadline: None,
        status: QuestStatus::Active,
        points: vec![QuestPoint {
            kind: QuestPointKind::Destination,
            wpos: Vec2::new(500, 600),
            actor: None,
        }],
    }
}

fn courier_with_spot(id: u64) -> QuestSummary {
    QuestSummary {
        id: QuestId(id),
        kind: QuestSummaryKind::Courier {
            task: CourierTask::Deliver(QuestItem::GnarlingCarving),
            recipient_name: Some("Luis".to_string()),
            destination: Some("Puerto Sur".to_string()),
        },
        giver_name: Some("Marta".to_string()),
        reward: Some((ItemResource::Coin, 250)),
        deadline: None,
        status: QuestStatus::Active,
        points: vec![
            QuestPoint {
                kind: QuestPointKind::Spot,
                wpos: Vec2::new(64, 96),
                actor: None,
            },
            QuestPoint {
                kind: QuestPointKind::Recipient,
                wpos: Vec2::new(900, 900),
                actor: Some(actor(9)),
            },
        ],
    }
}

// Comparable snapshots

#[test]
fn identical_snapshots_compare_equal() {
    // The server only resends a log that changed, so building the same
    // data twice must give equal values (no random seeds inside).
    assert_eq!(slay(1, QuestStatus::Active), slay(1, QuestStatus::Active));
    assert_eq!(courier_with_spot(2), courier_with_spot(2));
}

#[test]
fn moving_target_makes_snapshot_different() {
    let before = slay(1, QuestStatus::Active);
    let mut after = before.clone();
    after.points[0].wpos.x += 1;
    assert_ne!(before, after);
}

// Titles and status

#[test]
fn slay_title_names_the_target_body() {
    let title = slay(1, QuestStatus::Active).title();
    assert_eq!(key(&title), "quest-title-slay");
    // A wolf has no specific name, so the body localises as "creature".
    assert_eq!(arg_key(&title, "target"), "noun-creature");
}

#[test]
fn slay_title_survives_a_vanished_target() {
    let mut quest = slay(1, QuestStatus::ReadyToClaim);
    quest.kind = QuestSummaryKind::Slay { target: None };
    let title = quest.title();
    assert_eq!(key(&title), "quest-title-slay");
    assert_eq!(arg_key(&title, "target"), "noun-creature");
}

#[test]
fn escort_title_names_the_escortee_and_the_place() {
    let title = escort(2).title();
    assert_eq!(key(&title), "quest-title-escort");
    assert_eq!(arg_plain(&title, "name"), "Ana");
    assert_eq!(arg_plain(&title, "place"), "Bosque Alto");
}

fn with_task(mut quest: QuestSummary, task: CourierTask) -> QuestSummary {
    if let QuestSummaryKind::Courier { task: t, .. } = &mut quest.kind {
        *t = task;
    }
    quest
}

const CARVING: QuestItem = QuestItem::GnarlingCarving;
const LEAF: QuestItem = QuestItem::LegoomLeaf;

#[test]
fn message_title_names_the_recipient() {
    let title = with_task(courier_with_spot(3), CourierTask::Message).title();
    assert_eq!(key(&title), "quest-title-message");
    assert_eq!(arg_plain(&title, "name"), "Luis");
}

#[test]
fn deliver_title_names_the_item_and_the_recipient() {
    let title = courier_with_spot(3).title();
    assert_eq!(key(&title), "quest-title-deliver");
    assert_eq!(arg_key(&title, "item"), "quest-item-gnarling_carving");
    assert_eq!(arg_plain(&title, "name"), "Luis");
}

#[test]
fn fetch_title_names_the_item_and_who_wants_it() {
    let title = with_task(courier_with_spot(3), CourierTask::Fetch(LEAF)).title();
    assert_eq!(key(&title), "quest-title-fetch");
    assert_eq!(arg_key(&title, "item"), "quest-item-legoom_leaf");
    assert_eq!(arg_plain(&title, "name"), "Luis");
}

#[test]
fn quest_items_use_the_upstream_item_ids() {
    assert_eq!(CARVING.item_id(), "common.items.quest.gnarling_carving");
    assert_eq!(LEAF.item_id(), "common.items.quest.legoom_leaf");
}

#[test]
fn only_deliveries_and_fetches_require_an_item() {
    assert_eq!(courier_with_spot(3).required_item(), Some(CARVING));
    let fetch = with_task(courier_with_spot(3), CourierTask::Fetch(LEAF));
    assert_eq!(fetch.required_item(), Some(LEAF));
    let message = with_task(courier_with_spot(3), CourierTask::Message);
    assert_eq!(message.required_item(), None);
    assert_eq!(slay(1, QuestStatus::Active).required_item(), None);
}

#[test]
fn missing_names_fall_back_to_localised_placeholders() {
    let mut quest = escort(2);
    quest.giver_name = None;
    quest.kind = QuestSummaryKind::Escort { destination: None };
    let title = quest.title();
    assert_eq!(arg_key(&title, "name"), "quest-unknown-name");
    assert_eq!(arg_key(&title, "place"), "quest-unknown-place");
}

#[test]
fn status_text_tells_who_pays_when_ready_to_claim() {
    assert_eq!(
        key(&slay(1, QuestStatus::Active).status_text()),
        "quest-status-active"
    );
    let ready = slay(1, QuestStatus::ReadyToClaim).status_text();
    assert_eq!(key(&ready), "quest-status-ready_to_claim");
    assert_eq!(arg_plain(&ready, "name"), "Juan");
}

// Detail lines (panel and /quest <id>)

#[test]
fn detail_lines_follow_the_documented_order() {
    let lines = slay(1, QuestStatus::Active).detail_lines(Time(0.0));
    let keys = lines.iter().map(key).collect::<Vec<_>>();
    assert_eq!(keys, [
        "quest-title-slay",
        "quest-detail-giver",
        "quest-detail-reward",
        "quest-detail-time_left",
        "quest-status-active",
    ]);
    assert_eq!(arg_plain(&lines[1], "name"), "Juan");
    assert_eq!(arg_nat(&lines[2], "amount"), 1000);
}

#[test]
fn detail_lines_skip_missing_data() {
    // No reward and no deadline: those two lines are left out.
    let keys = escort(2)
        .detail_lines(Time(0.0))
        .iter()
        .map(|c| key(c).to_string())
        .collect::<Vec<_>>();
    assert_eq!(keys, [
        "quest-title-escort",
        "quest-detail-giver",
        "npc-response-quest-escort-where",
        "quest-status-active",
    ]);
}

fn todo_line(quest: &QuestSummary) -> Option<Content> {
    let lines = quest.detail_lines(Time(0.0));
    // The "what to do" line sits right before the status line.
    let todo = &lines[lines.len() - 2];
    key(todo).starts_with("npc-response-").then(|| todo.clone())
}

#[test]
fn deliveries_explain_where_the_item_comes_from() {
    let carving = todo_line(&courier_with_spot(3)).unwrap();
    assert_eq!(
        key(&carving),
        "npc-response-quest-courier-gnarling-carving-what-is-needed"
    );
    let leaf = todo_line(&with_task(courier_with_spot(3), CourierTask::Fetch(LEAF))).unwrap();
    assert_eq!(
        key(&leaf),
        "npc-response-quest-courier-legoom-leaf-what-is-needed"
    );
}

#[test]
fn messages_explain_who_to_talk_to() {
    let todo = todo_line(&with_task(courier_with_spot(3), CourierTask::Message)).unwrap();
    assert_eq!(key(&todo), "npc-response-quest-messenger-what-is-needed");
    assert_eq!(arg_plain(&todo, "name"), "Luis");
}

#[test]
fn escorts_explain_the_destination_when_known() {
    let todo = todo_line(&escort(2)).unwrap();
    assert_eq!(key(&todo), "npc-response-quest-escort-where");
    assert_eq!(arg_plain(&todo, "dst"), "Bosque Alto");
    let mut unknown = escort(2);
    unknown.kind = QuestSummaryKind::Escort { destination: None };
    assert_eq!(todo_line(&unknown), None);
}

#[test]
fn what_to_do_picks_the_same_wording_every_time() {
    // Upstream dialogue keys have several wordings chosen by a seed; a
    // random seed per call made the panel text change every frame.
    assert_eq!(escort(2).what_to_do(), escort(2).what_to_do());
    let message = with_task(courier_with_spot(3), CourierTask::Message);
    assert_eq!(message.what_to_do(), message.what_to_do());
}

#[test]
fn slays_have_no_extra_explanation() {
    assert_eq!(todo_line(&slay(1, QuestStatus::Active)), None);
}

#[test]
fn time_left_rounds_minutes_up() {
    // Deadline at 3600 s. 3000 s left = 50 min; 59 s left = 1 min.
    let quest = slay(1, QuestStatus::Active);
    let at = |now: f64| {
        quest
            .detail_lines(Time(now))
            .into_iter()
            .find(|c| key(c) == "quest-detail-time_left")
            .map(|c| arg_nat(&c, "mins"))
    };
    assert_eq!(at(600.0), Some(50));
    assert_eq!(at(3541.0), Some(1));
}

#[test]
fn time_left_is_whole_minutes_rounded_up() {
    let quest = slay(1, QuestStatus::Active);
    assert_eq!(quest.time_left(Time(600.0)), Some(TimeLeft::Minutes(50)));
    assert_eq!(quest.time_left(Time(3541.0)), Some(TimeLeft::Minutes(1)));
    assert_eq!(quest.time_left(Time(3600.0)), Some(TimeLeft::Expired));
    assert_eq!(escort(2).time_left(Time(0.0)), None);
}

#[test]
fn giver_text_names_who_gave_the_quest() {
    let giver = slay(1, QuestStatus::Active).giver_text().unwrap();
    assert_eq!(key(&giver), "quest-detail-giver");
    assert_eq!(arg_plain(&giver, "name"), "Juan");
    let mut nobody = escort(2);
    nobody.giver_name = None;
    assert_eq!(nobody.giver_text(), None);
}

#[test]
fn escortee_marker_says_who_to_escort() {
    let mut quest = escort(2);
    quest.points.insert(0, QuestPoint {
        kind: QuestPointKind::Escortee,
        wpos: Vec2::new(40, 50),
        actor: Some(actor(4)),
    });
    let markers = quest.markers(&[]);
    assert_eq!(markers[0].wpos, Vec2::new(40.0, 50.0));
    assert_eq!(markers[0].kind, MarkerKind::Character);
    let label = markers[0].label.as_ref().unwrap();
    assert_eq!(key(label), "hud-map-quest-escortee-label");
    assert_eq!(arg_plain(label, "name"), "Ana");
    assert_eq!(quest.focus(&[]), Some(Vec2::new(40, 50)));
}

#[test]
fn past_deadline_says_expired() {
    let lines = slay(1, QuestStatus::Active).detail_lines(Time(3600.0));
    let keys = lines.iter().map(key).collect::<Vec<_>>();
    assert!(keys.contains(&"quest-detail-expired"), "{keys:?}");
    assert!(!keys.contains(&"quest-detail-time_left"), "{keys:?}");
}

// Markers

#[test]
fn one_quest_marker_per_point_at_the_point_position() {
    let mut quest = escort(2);
    quest.points.push(QuestPoint {
        kind: QuestPointKind::Giver,
        wpos: Vec2::new(900, 900),
        actor: Some(actor(9)),
    });
    let markers = quest.markers(&[]);
    assert_eq!(markers.len(), 2);
    assert_eq!(markers[0].wpos, Vec2::new(500.0, 600.0));
    assert_eq!(markers[1].wpos, Vec2::new(900.0, 900.0));
    assert!(
        markers
            .iter()
            .all(|m| m.flags.contains(crate::map::MarkerFlags::IS_QUEST))
    );
}

#[test]
fn actor_markers_match_upstream_dialogue_markers() {
    // Upstream dialogue gives `Marker::with_id(target_actor)`; the client
    // relies on `is_same` to drop that stale copy.
    let ours = &slay(1, QuestStatus::Active).markers(&[])[0];
    let upstream = Marker::at(Vec2::zero()).with_id(actor(7));
    assert!(ours.is_same(&upstream));
}

#[test]
fn place_markers_are_stable_and_unique_per_quest() {
    let a1 = &escort(2).markers(&[])[0];
    let a2 = &escort(2).markers(&[])[0];
    let b = &escort(3).markers(&[])[0];
    assert!(a1.is_same(a2), "same quest, same point: same id");
    assert!(!a1.is_same(b), "different quests must not share ids");
}

#[test]
fn marker_kind_marks_people_as_characters() {
    assert_eq!(
        courier_with_spot(3).markers(&[])[0].kind,
        MarkerKind::Unknown
    );
    assert_eq!(
        courier_with_spot(3).markers(&[CARVING])[0].kind,
        MarkerKind::Character
    );
}

// Delivery phases: find the item, then take it

fn point_kinds(quest: &QuestSummary, held: &[QuestItem]) -> Vec<QuestPointKind> {
    quest.active_points(held).iter().map(|p| p.kind).collect()
}

#[test]
fn without_the_item_only_the_spot_is_shown() {
    assert_eq!(point_kinds(&courier_with_spot(3), &[]), [
        QuestPointKind::Spot
    ]);
    // Holding some other quest item changes nothing.
    assert_eq!(point_kinds(&courier_with_spot(3), &[LEAF]), [
        QuestPointKind::Spot
    ]);
}

#[test]
fn with_the_item_the_recipient_comes_first_and_the_spot_stays() {
    // The spot stays so the player can gather more on the way.
    assert_eq!(point_kinds(&courier_with_spot(3), &[CARVING]), [
        QuestPointKind::Recipient,
        QuestPointKind::Spot
    ]);
}

#[test]
fn an_item_without_a_spot_has_no_marker_until_it_is_found() {
    let mut leaf = with_task(courier_with_spot(3), CourierTask::Deliver(LEAF));
    leaf.points.retain(|p| p.kind != QuestPointKind::Spot);
    assert!(point_kinds(&leaf, &[]).is_empty());
    assert_eq!(point_kinds(&leaf, &[LEAF]), [QuestPointKind::Recipient]);
}

#[test]
fn messages_always_show_the_recipient() {
    let message = with_task(courier_with_spot(3), CourierTask::Message);
    assert_eq!(point_kinds(&message, &[]), [QuestPointKind::Recipient]);
}

#[test]
fn slays_and_escorts_show_every_point() {
    assert_eq!(point_kinds(&escort(2), &[]), [QuestPointKind::Destination]);
    assert_eq!(point_kinds(&slay(1, QuestStatus::Active), &[CARVING]), [
        QuestPointKind::Target
    ]);
}

#[test]
fn holding_the_item_tells_where_to_take_it() {
    let phase = courier_with_spot(3).phase_text(&[CARVING]).unwrap();
    assert_eq!(key(&phase), "quest-phase-take_item");
    assert_eq!(arg_key(&phase, "item"), "quest-item-gnarling_carving");
    assert_eq!(arg_plain(&phase, "name"), "Luis");
    assert_eq!(courier_with_spot(3).phase_text(&[]), None);
    let message = with_task(courier_with_spot(3), CourierTask::Message);
    assert_eq!(message.phase_text(&[CARVING]), None);
}

// Slay target names

#[test]
fn a_slain_target_keeps_its_last_known_body() {
    let old = vec![slay(1, QuestStatus::Active), slay(2, QuestStatus::Active)];
    let mut new = vec![
        slay(1, QuestStatus::ReadyToClaim),
        slay(3, QuestStatus::Active),
    ];
    for q in &mut new {
        q.kind = QuestSummaryKind::Slay { target: None };
    }
    keep_known_targets(&old, &mut new);
    assert_eq!(new[0].kind, QuestSummaryKind::Slay {
        target: Some(wolf())
    });
    // A quest the client never saw keeps the generic name.
    assert_eq!(new[1].kind, QuestSummaryKind::Slay { target: None });
}

#[test]
fn ready_to_claim_marker_points_at_the_giver() {
    let markers = slay(1, QuestStatus::ReadyToClaim).markers(&[]);
    assert_eq!(markers.len(), 1);
    assert_eq!(markers[0].wpos, Vec2::new(10.0, 20.0));
    assert_eq!(
        key(markers[0].label.as_ref().unwrap()),
        "hud-map-quest-giver-label"
    );
}

#[test]
fn focus_is_the_first_active_point() {
    assert_eq!(courier_with_spot(3).focus(&[]), Some(Vec2::new(64, 96)));
    assert_eq!(
        courier_with_spot(3).focus(&[CARVING]),
        Some(Vec2::new(900, 900))
    );
    let mut empty = escort(2);
    empty.points.clear();
    assert_eq!(empty.focus(&[]), None);
}

// Diff (client notifications)

#[test]
fn diff_of_equal_logs_is_empty() {
    let log = vec![slay(1, QuestStatus::Active), escort(2)];
    assert!(diff(&log, &log).is_empty());
}

#[test]
fn diff_reports_started_and_ended_quests() {
    let old = vec![slay(1, QuestStatus::Active)];
    let new = vec![escort(2)];
    let d = diff(&old, &new);
    assert_eq!(d.started.iter().map(|q| q.id).collect::<Vec<_>>(), [
        QuestId(2)
    ]);
    assert_eq!(d.ended.iter().map(|q| q.id).collect::<Vec<_>>(), [QuestId(
        1
    )]);
    assert!(d.ready_to_claim.is_empty());
}

#[test]
fn diff_reports_the_switch_to_ready_to_claim_once() {
    let active = vec![slay(1, QuestStatus::Active)];
    let ready = vec![slay(1, QuestStatus::ReadyToClaim)];
    let d = diff(&active, &ready);
    assert_eq!(d.ready_to_claim.len(), 1);
    assert!(d.started.is_empty() && d.ended.is_empty());
    // Already ready in both: nothing new to say.
    assert!(diff(&ready, &ready).is_empty());
}

#[test]
fn a_quest_that_starts_ready_is_only_started() {
    let d = diff(&[], &[slay(1, QuestStatus::ReadyToClaim)]);
    assert_eq!(d.started.len(), 1);
    assert!(d.ready_to_claim.is_empty());
}

#[test]
fn position_changes_alone_are_not_notified() {
    let old = vec![slay(1, QuestStatus::Active)];
    let mut new = old.clone();
    new[0].points[0].wpos.x += 50;
    assert!(diff(&old, &new).is_empty());
}

// /quests and /quest <id>

#[test]
fn quests_command_without_quests() {
    let lines = command_response(&[], None, Time(0.0)).unwrap();
    assert_eq!(lines.iter().map(key).collect::<Vec<_>>(), [
        "command-quests-empty"
    ]);
}

#[test]
fn quests_command_lists_every_quest_sorted_by_id() {
    let log = vec![escort(5), slay(2, QuestStatus::ReadyToClaim)];
    let lines = command_response(&log, None, Time(0.0)).unwrap();
    assert_eq!(lines.len(), 3);
    assert_eq!(key(&lines[0]), "command-quests-header");
    assert_eq!(arg_nat(&lines[0], "count"), 2);
    assert_eq!(key(&lines[1]), "command-quests-entry");
    assert_eq!(arg_nat(&lines[1], "id"), 2);
    assert_eq!(arg_key(&lines[1], "title"), "quest-title-slay");
    assert_eq!(arg_key(&lines[1], "status"), "quest-status-ready_to_claim");
    assert_eq!(arg_nat(&lines[2], "id"), 5);
}

#[test]
fn quest_command_shows_the_detail_lines() {
    let log = vec![slay(2, QuestStatus::Active), escort(5)];
    let lines = command_response(&log, Some(5), Time(0.0)).unwrap();
    assert_eq!(
        lines.iter().map(key).collect::<Vec<_>>(),
        escort(5)
            .detail_lines(Time(0.0))
            .iter()
            .map(key)
            .collect::<Vec<_>>()
    );
}

#[test]
fn quest_command_rejects_ids_outside_the_players_log() {
    let log = vec![slay(2, QuestStatus::Active)];
    let err = command_response(&log, Some(99), Time(0.0)).unwrap_err();
    assert_eq!(key(&err), "command-quest-not_found");
    assert_eq!(arg_nat(&err, "id"), 99);
}
