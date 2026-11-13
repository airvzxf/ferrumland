use super::*;
use crate::data::{
    Actor, Site,
    actor::SimulationMode,
    quest::{CourierQuest, CourierQuestInstance, Payload, Quest, Recipient},
};
use common::{
    character::CharacterId,
    comp::{Body, humanoid, quadruped_medium},
    resources::Time,
    rtsim::{ItemResource, QuestId, Role},
};
use std::num::NonZeroU32;
use vek::{Vec2, Vec3};

// World fixture

struct World {
    actors: Actors,
    quests: Quests,
    sites: Sites,
    player: ActorId,
    giver: ActorId,
    now: Time,
}

fn human() -> Body { Body::Humanoid(humanoid::Body::random()) }

fn wolf() -> Body {
    Body::QuadrupedMedium(quadruped_medium::Body {
        species: quadruped_medium::Species::Wolf,
        body_type: quadruped_medium::BodyType::Female,
    })
}

impl World {
    fn new() -> Self {
        let mut actors = Actors::default();
        let player = actors.create_actor(Actor::new_character(
            CharacterId(1),
            1,
            Vec3::new(0.0, 0.0, 0.0),
            human(),
            SimulationMode::Loaded,
        ));
        let giver = actors.create_actor(Actor::new_npc(
            2,
            Vec3::new(10.0, 20.0, 0.0),
            human(),
            Role::Civilised(None),
        ));
        Self {
            actors,
            quests: Quests::default(),
            sites: Sites::default(),
            player,
            giver,
            now: Time(0.0),
        }
    }

    fn npc(&mut self, seed: u32, wpos: Vec2<f32>, body: Body, role: Role) -> ActorId {
        self.actors
            .create_actor(Actor::new_npc(seed, wpos.with_z(0.0), body, role))
    }

    fn site(&mut self, wpos: Vec2<i32>) -> SiteId {
        self.sites.create(Site {
            seed: 0,
            wpos,
            faction: None,
            known_reports: Default::default(),
            count_loaded_chunks: 0,
            world_site: None,
            population: Default::default(),
            nearby_sites_by_size: Vec::new(),
        })
    }

    fn add(&mut self, quest: Quest) -> QuestId {
        let id = self.quests.register();
        self.quests.create(id, quest);
        id
    }

    fn log(&self) -> Vec<QuestSummary> {
        quest_log(
            &self.actors,
            &self.quests,
            &self.sites,
            self.player,
            self.now,
            |_| Some("Bosque Alto".to_string()),
        )
    }

    fn abandon(&mut self, id: QuestId) -> bool {
        abandon(&mut self.quests, &self.actors, self.player, id, self.now)
    }

    fn ids(&self) -> Vec<QuestId> { self.log().iter().map(|q| q.id).collect() }
}

fn courier(w: &World, recipient: ActorId, spot: Option<Vec2<i32>>) -> CourierQuestInstance {
    CourierQuestInstance {
        kind: CourierQuest::Message,
        spot,
        source_site: None,
        source_actor: w.giver,
        target_actor: recipient,
        target_site: None,
        messenger: w.player,
        distance: NonZeroU32::new(100).unwrap(),
    }
}

// Which quests belong in the log

#[test]
fn empty_world_gives_empty_log() {
    assert!(World::new().log().is_empty());
}

#[test]
fn only_quests_the_player_works_on_are_listed() {
    let mut w = World::new();
    let wolf = w.npc(3, Vec2::new(100.0, 200.0), wolf(), Role::Monster);
    let other = w.npc(4, Vec2::new(5.0, 5.0), human(), Role::Civilised(None));
    let mine = w.add(Quest::slay(w.giver, wolf, w.player));
    // Same target, but someone else must slay it.
    w.add(Quest::slay(w.giver, wolf, other));
    let ids = w.log().iter().map(|q| q.id).collect::<Vec<_>>();
    assert_eq!(ids, [mine]);
}

#[test]
fn resolved_quests_disappear() {
    let mut w = World::new();
    let wolf = w.npc(3, Vec2::new(100.0, 200.0), wolf(), Role::Monster);
    let id = w.add(Quest::slay(w.giver, wolf, w.player));
    assert_eq!(w.log().len(), 1);
    assert!(w.quests.get(id).unwrap().resolve(w.giver, true).is_some());
    assert!(w.log().is_empty());
}

#[test]
fn log_is_sorted_by_quest_id() {
    let mut w = World::new();
    let mut ids = Vec::new();
    for seed in 0..8 {
        let wolf = w.npc(10 + seed, Vec2::new(1.0, 1.0), wolf(), Role::Monster);
        ids.push(w.add(Quest::slay(w.giver, wolf, w.player)));
    }
    let listed = w.log().iter().map(|q| q.id.0).collect::<Vec<_>>();
    let mut expected = ids.iter().map(|id| id.0).collect::<Vec<_>>();
    expected.sort_unstable();
    assert_eq!(listed, expected);
}

#[test]
fn building_twice_gives_equal_logs() {
    let mut w = World::new();
    let wolf = w.npc(3, Vec2::new(100.0, 200.0), wolf(), Role::Monster);
    w.add(Quest::slay(w.giver, wolf, w.player).with_deposit(ItemResource::Coin, 1000.0));
    assert_eq!(w.log(), w.log());
}

// Slay

#[test]
fn slay_points_at_the_living_target() {
    let mut w = World::new();
    let wolf_id = w.npc(3, Vec2::new(100.7, 200.2), wolf(), Role::Monster);
    w.add(
        Quest::slay(w.giver, wolf_id, w.player)
            .with_deposit(ItemResource::Coin, 1000.9)
            .with_timeout(Time(3600.0)),
    );
    let q = &w.log()[0];
    assert_eq!(q.status, QuestStatus::Active);
    assert_eq!(q.kind, QuestSummaryKind::Slay {
        target: Some(wolf())
    });
    assert_eq!(q.points, [QuestPoint {
        kind: QuestPointKind::Target,
        wpos: Vec2::new(100, 200),
        actor: Some(wolf_id),
    }]);
    assert_eq!(q.reward, Some((ItemResource::Coin, 1000)), "rounded down");
    assert_eq!(q.deadline, Some(Time(3600.0)));
    assert!(q.giver_name.is_some(), "humanoid givers have a name");
}

#[test]
fn slay_follows_the_target_when_it_moves() {
    let mut w = World::new();
    let wolf_id = w.npc(3, Vec2::new(100.0, 200.0), wolf(), Role::Monster);
    w.add(Quest::slay(w.giver, wolf_id, w.player));
    let before = w.log();
    w.actors.get_mut(wolf_id).unwrap().wpos = Vec3::new(140.0, 260.0, 0.0);
    let after = w.log();
    assert_ne!(before, after);
    assert_eq!(after[0].points[0].wpos, Vec2::new(140, 260));
}

#[test]
fn slay_is_ready_to_claim_once_the_target_is_gone() {
    // rtsim removes dead actors. Whoever killed it, the player only has to
    // go back to the giver: the marker moves there.
    let mut w = World::new();
    let wolf_id = w.npc(3, Vec2::new(100.0, 200.0), wolf(), Role::Monster);
    w.add(Quest::slay(w.giver, wolf_id, w.player));
    w.actors.actors.remove(wolf_id);
    let q = &w.log()[0];
    assert_eq!(q.status, QuestStatus::ReadyToClaim);
    assert_eq!(q.kind, QuestSummaryKind::Slay { target: None });
    assert_eq!(q.points, [QuestPoint {
        kind: QuestPointKind::Giver,
        wpos: Vec2::new(10, 20),
        actor: Some(w.giver),
    }]);
}

#[test]
fn slay_without_target_nor_giver_leaves_the_log() {
    let mut w = World::new();
    let wolf_id = w.npc(3, Vec2::new(100.0, 200.0), wolf(), Role::Monster);
    w.add(Quest::slay(w.giver, wolf_id, w.player));
    w.actors.actors.remove(wolf_id);
    w.actors.actors.remove(w.giver);
    // Nobody is left to pay for it (#10).
    assert!(w.log().is_empty());
}

// Escort

#[test]
fn escort_points_at_the_escortee_then_the_destination() {
    let mut w = World::new();
    let site = w.site(Vec2::new(500, 600));
    // The escortee is the giver and the arbiter.
    w.add(Quest::escort(w.giver, w.player, site));
    let q = &w.log()[0];
    assert_eq!(q.kind, QuestSummaryKind::Escort {
        destination: Some("Bosque Alto".to_string())
    });
    assert_eq!(q.giver_name, w.actors.get(w.giver).unwrap().get_name());
    let escortee = w.actors.get(w.giver).unwrap().wpos.xy().as_();
    assert_eq!(q.points, [
        QuestPoint {
            kind: QuestPointKind::Escortee,
            wpos: escortee,
            actor: Some(w.giver),
        },
        QuestPoint {
            kind: QuestPointKind::Destination,
            wpos: Vec2::new(500, 600),
            actor: None,
        }
    ]);
}

#[test]
fn escort_by_someone_else_is_not_listed() {
    let mut w = World::new();
    let site = w.site(Vec2::new(500, 600));
    let other = w.npc(4, Vec2::new(5.0, 5.0), human(), Role::Civilised(None));
    w.add(Quest::escort(w.giver, other, site));
    assert!(w.log().is_empty());
}

// Courier

#[test]
fn courier_points_at_the_recipient() {
    let mut w = World::new();
    let recipient = w.npc(5, Vec2::new(900.0, 900.0), human(), Role::Civilised(None));
    let instance = courier(&w, recipient, None);
    w.add(Quest::courier(recipient, instance).with_deposit(ItemResource::Coin, 250.0));
    let q = &w.log()[0];
    assert_eq!(q.kind, QuestSummaryKind::Courier {
        task: CourierTask::Message,
        recipient_name: w.actors.get(recipient).unwrap().get_name(),
        destination: None,
    });
    assert_eq!(q.giver_name, w.actors.get(w.giver).unwrap().get_name());
    assert_eq!(q.reward, Some((ItemResource::Coin, 250)));
    assert_eq!(q.points, [QuestPoint {
        kind: QuestPointKind::Recipient,
        wpos: Vec2::new(900, 900),
        actor: Some(recipient),
    }]);
}

#[test]
fn courier_spot_comes_first_in_world_coordinates() {
    let mut w = World::new();
    let recipient = w.npc(5, Vec2::new(900.0, 900.0), human(), Role::Civilised(None));
    // Spots are stored as chunk positions; a chunk is 32 blocks wide.
    let instance = courier(&w, recipient, Some(Vec2::new(2, 3)));
    w.add(Quest::courier(recipient, instance));
    let points = &w.log()[0].points;
    assert_eq!(points.len(), 2);
    assert_eq!(points[0], QuestPoint {
        kind: QuestPointKind::Spot,
        wpos: Vec2::new(64, 96),
        actor: None,
    });
    assert_eq!(points[1].kind, QuestPointKind::Recipient);
}

fn task_of(kind: CourierQuest) -> CourierTask {
    let mut w = World::new();
    let recipient = w.npc(5, Vec2::new(900.0, 900.0), human(), Role::Civilised(None));
    let instance = CourierQuestInstance {
        kind,
        ..courier(&w, recipient, None)
    };
    w.add(Quest::courier(recipient, instance));
    match w.log()[0].kind {
        QuestSummaryKind::Courier { task, .. } => task,
        ref other => panic!("expected a courier quest, got {other:?}"),
    }
}

#[test]
fn courier_variants_become_tasks() {
    use common::quest_log::QuestItem::*;
    assert_eq!(task_of(CourierQuest::Message), CourierTask::Message);
    for (payload, item) in [
        (Payload::GnarlingCarving, GnarlingCarving),
        (Payload::LegoomLeaf, LegoomLeaf),
    ] {
        assert_eq!(
            task_of(CourierQuest::Deliver {
                payload,
                recipient: Recipient::Other,
            }),
            CourierTask::Deliver(item)
        );
        assert_eq!(
            task_of(CourierQuest::Deliver {
                payload,
                recipient: Recipient::Giver,
            }),
            CourierTask::Fetch(item)
        );
    }
}

#[test]
fn quest_items_match_the_items_rtsim_asks_for() {
    for payload in [Payload::GnarlingCarving, Payload::LegoomLeaf] {
        let kind = CourierQuest::Deliver {
            payload,
            recipient: Recipient::Giver,
        };
        let w = World::new();
        let required = CourierQuestInstance {
            kind,
            ..courier(&w, w.giver, None)
        }
        .get_required_items()
        .unwrap();
        let item = match task_of(kind) {
            CourierTask::Fetch(item) => item,
            other => panic!("expected a fetch, got {other:?}"),
        };
        assert_eq!(required.len(), 1);
        assert_eq!(required[0].0.id(), item.item_id());
    }
}

// Quests that can no longer be done leave the log (#10)

#[test]
fn quest_whose_arbiter_was_cleaned_up_leaves_the_log() {
    let mut w = World::new();
    let wolf = w.npc(3, Vec2::new(100.0, 200.0), wolf(), Role::Monster);
    let recipient = w.npc(4, Vec2::new(50.0, 50.0), human(), Role::Civilised(None));
    w.add(Quest::slay(w.giver, wolf, w.player));
    let delivery = w.add(Quest::courier(recipient, courier(&w, recipient, None)));
    assert_eq!(w.log().len(), 2);
    // rtsim removes dead NPCs, so nobody is left to resolve the delivery.
    w.actors.remove(recipient);
    assert!(!w.ids().contains(&delivery));
    assert_eq!(w.log().len(), 1);
}

#[test]
fn quest_whose_arbiter_is_dead_leaves_the_log() {
    let mut w = World::new();
    let recipient = w.npc(4, Vec2::new(50.0, 50.0), human(), Role::Civilised(None));
    w.add(Quest::courier(recipient, courier(&w, recipient, None)));
    w.actors[recipient].presence = Some(crate::data::actor::Presence {
        health_fraction: 0.0,
    });
    assert!(w.log().is_empty());
}

#[test]
fn quest_leaves_the_log_once_its_deadline_passes() {
    let mut w = World::new();
    let recipient = w.npc(4, Vec2::new(50.0, 50.0), human(), Role::Civilised(None));
    w.add(Quest::courier(recipient, courier(&w, recipient, None)).with_timeout(Time(600.0)));
    w.now = Time(599.0);
    assert_eq!(w.log().len(), 1);
    w.now = Time(600.0);
    assert!(w.log().is_empty());
}

#[test]
fn quest_without_deadline_never_expires() {
    let mut w = World::new();
    let recipient = w.npc(4, Vec2::new(50.0, 50.0), human(), Role::Civilised(None));
    w.add(Quest::courier(recipient, courier(&w, recipient, None)));
    w.now = Time(1.0e9);
    assert_eq!(w.log().len(), 1);
}

// Abandoning a quest from the log (#11)

#[test]
fn abandoned_quest_leaves_the_log_and_is_due_now() {
    let mut w = World::new();
    let recipient = w.npc(4, Vec2::new(50.0, 50.0), human(), Role::Civilised(None));
    let id =
        w.add(Quest::courier(recipient, courier(&w, recipient, None)).with_timeout(Time(9000.0)));
    w.now = Time(120.0);
    assert!(w.abandon(id));
    assert!(w.log().is_empty());
    // The arbiter's own timeout check resolves it and takes the deposit back.
    assert_eq!(w.quests.get(id).unwrap().timeout, Some(Time(120.0)));
    assert_eq!(w.quests.get(id).unwrap().resolution(), None);
}

#[test]
fn abandoning_a_quest_without_deadline_gives_it_one() {
    let mut w = World::new();
    let wolf = w.npc(3, Vec2::new(100.0, 200.0), wolf(), Role::Monster);
    let id = w.add(Quest::slay(w.giver, wolf, w.player));
    w.now = Time(5.0);
    assert!(w.abandon(id));
    assert_eq!(w.quests.get(id).unwrap().timeout, Some(Time(5.0)));
}

#[test]
fn cannot_abandon_a_quest_someone_else_works_on() {
    let mut w = World::new();
    let wolf = w.npc(3, Vec2::new(100.0, 200.0), wolf(), Role::Monster);
    let other = w.npc(4, Vec2::new(5.0, 5.0), human(), Role::Civilised(None));
    let id = w.add(Quest::slay(w.giver, wolf, other).with_timeout(Time(900.0)));
    assert!(!w.abandon(id));
    assert_eq!(w.quests.get(id).unwrap().timeout, Some(Time(900.0)));
}

#[test]
fn cannot_abandon_an_unknown_or_finished_quest() {
    let mut w = World::new();
    let wolf = w.npc(3, Vec2::new(100.0, 200.0), wolf(), Role::Monster);
    let id = w.add(Quest::slay(w.giver, wolf, w.player));
    assert!(!w.abandon(QuestId(id.0 + 100)));
    assert!(w.quests.get(id).unwrap().resolve(w.giver, true).is_some());
    assert!(!w.abandon(id));
}
