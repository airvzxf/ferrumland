//! The quest log travels as `ServerGeneral::QuestLog`. These tests pin how it
//! is encoded and who is allowed to receive it.

use common::{
    character::CharacterId,
    comp::PresenceKind,
    quest_log::{
        CourierTask, QuestItem, QuestPoint, QuestPointKind, QuestStatus, QuestSummary,
        QuestSummaryKind,
    },
    resources::Time,
    rtsim::{ItemResource, QuestId},
};
use vek::Vec2;
use veloren_common_net::msg::{ClientType, ServerGeneral, ServerMsg};

// Same encoding as the network layer (`network/src/message.rs`).
fn encode(msg: &ServerGeneral) -> Vec<u8> {
    bincode::serde::encode_to_vec(msg, bincode::config::legacy()).expect("encode")
}

fn decode(bytes: &[u8]) -> ServerGeneral {
    bincode::serde::decode_from_slice(bytes, bincode::config::legacy())
        .expect("decode")
        .0
}

fn sample_log() -> Vec<QuestSummary> {
    vec![
        QuestSummary {
            id: QuestId(1),
            kind: QuestSummaryKind::Slay { target: None },
            giver_name: Some("Juan".to_string()),
            reward: Some((ItemResource::Coin, 1000)),
            deadline: Some(Time(3600.0)),
            status: QuestStatus::ReadyToClaim,
            points: vec![QuestPoint {
                kind: QuestPointKind::Giver,
                wpos: Vec2::new(10, 20),
                actor: None,
            }],
        },
        QuestSummary {
            id: QuestId(2),
            kind: QuestSummaryKind::Courier {
                task: CourierTask::Fetch(QuestItem::LegoomLeaf),
                recipient_name: None,
                destination: Some("Puerto Sur".to_string()),
            },
            giver_name: None,
            reward: None,
            deadline: None,
            status: QuestStatus::Active,
            points: Vec::new(),
        },
    ]
}

#[test]
fn quest_log_survives_a_bincode_round_trip() {
    let msg = ServerGeneral::QuestLog(sample_log());
    match decode(&encode(&msg)) {
        ServerGeneral::QuestLog(log) => assert_eq!(log, sample_log()),
        other => panic!("decoded into the wrong variant: {other:?}"),
    }
}

#[test]
fn empty_quest_log_is_a_valid_message() {
    // An empty log is how the server says "you have no quests left".
    assert!(matches!(
        decode(&encode(&ServerGeneral::QuestLog(Vec::new()))),
        ServerGeneral::QuestLog(log) if log.is_empty()
    ));
}

#[test]
fn quest_log_is_only_for_players_in_game() {
    let msg = ServerMsg::General(ServerGeneral::QuestLog(sample_log()));
    let in_game = Some(PresenceKind::Character(CharacterId(1)));
    assert!(msg.verify(ClientType::Game, true, in_game));
    // Character selection screen: no presence yet.
    assert!(!msg.verify(ClientType::Game, true, None));
    // Chat-only clients never play.
    assert!(!msg.verify(ClientType::ChatOnly, true, in_game));
}
