use super::*;
use crate::data::quest::{COURIER_QUEST_VARIANTS, CourierQuest, CourierQuestInstance};
use common::{
    comp::Content,
    map::{MarkerFlags, MarkerKind},
    resources::Time,
    rtsim::{ActorId, QuestId},
};
use std::num::NonZeroU32;

const FARMER: Role = Role::Civilised(Some(Profession::Farmer));

#[test]
fn a_jobless_villager_with_coins_offers_quests() {
    assert!(offers_quests(None, &FARMER, MIN_QUEST_DEPOSIT));
    assert!(offers_quests(None, &Role::Civilised(None), 5000));
}

#[test]
fn a_villager_without_the_cheapest_deposit_offers_nothing() {
    assert!(!offers_quests(None, &FARMER, MIN_QUEST_DEPOSIT - 1));
    assert!(!offers_quests(None, &FARMER, 0));
}

#[test]
fn a_villager_with_a_job_offers_nothing() {
    let hired = Job::Hired(ActorId::default(), Time(0.0));
    let on_quest = Job::Quest(QuestId(0));
    assert!(!offers_quests(Some(&hired), &FARMER, 5000));
    assert!(!offers_quests(Some(&on_quest), &FARMER, 5000));
}

#[test]
fn hostile_people_offer_nothing() {
    for profession in [
        Profession::Cultist,
        Profession::Pirate(false),
        Profession::Pirate(true),
    ] {
        assert!(!offers_quests(
            None,
            &Role::Civilised(Some(profession)),
            5000
        ));
    }
}

#[test]
fn animals_and_monsters_offer_nothing() {
    for role in [Role::Wild, Role::Monster, Role::Vehicle] {
        assert!(!offers_quests(None, &role, 5000));
    }
}

fn shortest(kind: CourierQuest) -> f32 {
    CourierQuestInstance {
        kind,
        spot: None,
        source_site: None,
        source_actor: ActorId::default(),
        target_actor: ActorId::default(),
        target_site: None,
        messenger: ActorId::default(),
        distance: NonZeroU32::new(1).unwrap(),
    }
    .get_reward()
}

#[test]
fn no_courier_quest_is_cheaper_than_the_minimum() {
    for kind in COURIER_QUEST_VARIANTS {
        assert!(shortest(kind) >= MIN_QUEST_DEPOSIT as f32, "{kind:?}");
    }
}

#[test]
fn the_minimum_is_the_shortest_message_quest() {
    assert_eq!(shortest(CourierQuest::Message), MIN_QUEST_DEPOSIT as f32);
}

#[test]
fn givers_count_within_range_only() {
    let player = Vec2::new(100.0, 100.0);
    assert!(in_range(player, player));
    assert!(in_range(player, player + Vec2::new(RANGE, 0.0)));
    assert!(!in_range(player, player + Vec2::new(RANGE + 1.0, 0.0)));
    assert!(!in_range(player, player + Vec2::new(RANGE, 10.0)));
}

#[test]
fn a_giver_marker_is_a_question_mark_with_the_npc_name() {
    let name = Content::Plain("Boring Clotherg".to_string());
    let m = marker(ActorId::default(), Vec2::new(10.0, 20.0), name.clone());
    assert_eq!(m.kind, MarkerKind::Unknown);
    assert_eq!(m.wpos, Vec2::new(10.0, 20.0));
    assert_eq!(m.label, Some(name));
}

#[test]
fn a_giver_marker_is_flagged_as_a_giver_not_as_a_quest() {
    let m = marker(
        ActorId::default(),
        Vec2::zero(),
        Content::Plain(String::new()),
    );
    assert!(m.flags.contains(MarkerFlags::IS_QUEST_GIVER));
    assert!(!m.flags.contains(MarkerFlags::IS_QUEST));
}

#[test]
fn a_giver_keeps_its_marker_identity_while_it_walks() {
    let a = marker(
        ActorId::default(),
        Vec2::zero(),
        Content::Plain(String::new()),
    );
    let b = marker(
        ActorId::default(),
        Vec2::new(5.0, 5.0),
        Content::Plain(String::new()),
    );
    assert!(a.is_same(&b));
}
