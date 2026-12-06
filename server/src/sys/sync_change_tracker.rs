//! Remembers on which tick the physics components (`Pos`, `Vel` and `Ori`) of
//! each entity last changed, so that `entity_sync` can stop resending them to
//! clients while the entity stands still.
//!
//! Clients extrapolate an entity's physics from the last two values they
//! received (see `common_net::sync::interpolation`). If they only got the final
//! value once, they would keep sliding the entity in the direction it was
//! moving. So the updates go on for a while after the last change, until every
//! client got the final value at least twice.

use common::comp::{Last, Ori, Pos, Vel};

/// Number of ticks after the last change during which the physics components
/// keep being sent at the normal, distance based rate.
///
/// The longest period of that rate is 32 ticks. 96 ticks give every client at
/// least two updates with the final value, even if the client crosses one of
/// the distance thresholds in the meantime.
pub const SEND_AFTER_CHANGE_TICKS: u64 = 96;

/// Entities that stand still still get one update every this many ticks, to
/// correct any drift in the clients.
pub const REFRESH_TICKS: u64 = 64;

/// Speed, in blocks per second, below which an entity counts as standing still.
///
/// When an entity stops, friction shrinks its velocity by a fixed factor every
/// tick. The velocity then goes on changing for about 10 seconds, through ever
/// smaller values down to subnormal numbers, while the position stopped
/// changing long before. A change between two velocities
/// below this speed is therefore not a change. By the time the updates stop,
/// 96 ticks later, the velocity sent to the clients is many orders of magnitude
/// smaller still, so their extrapolation from the last two values stays still.
pub const STILL_SPEED: f32 = 1e-3;

/// The tick of the last physics change of each entity.
#[derive(Default)]
pub struct SyncChangeTracker {
    /// Indexed by entity id. `u64::MAX` marks an entity with no recorded
    /// change, which is always sent.
    last_change: Vec<u64>,
}

impl SyncChangeTracker {
    /// Records that the physics components of the entity changed on `tick`.
    pub fn record_change(&mut self, entity_id: u32, tick: u64) {
        let index = entity_id as usize;
        if index >= self.last_change.len() {
            self.last_change.resize(index + 1, u64::MAX);
        }
        self.last_change[index] = tick;
    }

    /// Whether the physics components of the entity changed recently enough
    /// that they should still be sent at the normal rate.
    pub fn changed_recently(&self, entity_id: u32, tick: u64) -> bool {
        self.last_change
            .get(entity_id as usize)
            .is_none_or(|&last| tick.saturating_sub(last) < SEND_AFTER_CHANGE_TICKS)
    }

    /// Whether `tick` is a periodic refresh of an entity that stands still.
    /// Staggered by entity id, so that the refreshes are spread across ticks.
    pub fn is_refresh_tick(entity_id: u32, tick: u64) -> bool {
        (tick + entity_id as u64).is_multiple_of(REFRESH_TICKS)
    }
}

/// Whether any physics component differs from its value on the previous tick.
/// A component without a previous value counts as changed, and a velocity that
/// stays below [`STILL_SPEED`] does not.
pub fn physics_changed(
    pos: &Pos,
    vel: Option<&Vel>,
    ori: Option<&Ori>,
    last_pos: Option<&Last<Pos>>,
    last_vel: Option<&Last<Vel>>,
    last_ori: Option<&Last<Ori>>,
) -> bool {
    fn differs<T: PartialEq>(current: Option<&T>, last: Option<&T>) -> bool {
        current.is_some_and(|current| last != Some(current))
    }

    fn is_still(vel: &Vel) -> bool { vel.0.magnitude_squared() < STILL_SPEED.powi(2) }

    let vel_changed = match (vel, last_vel) {
        (Some(vel), Some(Last(last))) => vel != last && !(is_still(vel) && is_still(last)),
        (vel, _) => vel.is_some(),
    };

    differs(Some(pos), last_pos.map(|l| &l.0))
        || vel_changed
        || differs(ori, last_ori.map(|l| &l.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vek::Vec3;

    /// Ticks on which an entity is sent to a client at `period` ticks of the
    /// distance based rate, following the rules of `entity_sync`.
    fn sent_ticks(
        tracker: &SyncChangeTracker,
        id: u32,
        period: u64,
        ticks: std::ops::Range<u64>,
    ) -> Vec<u64> {
        ticks
            .filter(|&tick| {
                if tracker.changed_recently(id, tick) {
                    (tick + id as u64).is_multiple_of(period)
                } else {
                    SyncChangeTracker::is_refresh_tick(id, tick)
                }
            })
            .collect()
    }

    #[test]
    fn unknown_entities_are_sent() {
        let mut tracker = SyncChangeTracker::default();
        assert!(tracker.changed_recently(5, 1_000));
        tracker.record_change(9, 0);
        assert!(tracker.changed_recently(5, 1_000));
        assert!(!tracker.changed_recently(9, 1_000));
    }

    #[test]
    fn stops_some_time_after_the_last_change() {
        let mut tracker = SyncChangeTracker::default();
        tracker.record_change(3, 100);
        assert!(tracker.changed_recently(3, 100));
        assert!(tracker.changed_recently(3, 100 + SEND_AFTER_CHANGE_TICKS - 1));
        assert!(!tracker.changed_recently(3, 100 + SEND_AFTER_CHANGE_TICKS));
        tracker.record_change(3, 500);
        assert!(tracker.changed_recently(3, 500));
    }

    #[test]
    fn every_period_gets_the_final_value_twice() {
        for period in [1, 2, 3, 6, 8, 16, 32] {
            for id in 0..64 {
                for last_change in 1_000..1_064 {
                    let mut tracker = SyncChangeTracker::default();
                    tracker.record_change(id, last_change);
                    let sent = sent_ticks(
                        &tracker,
                        id,
                        period,
                        last_change..last_change + SEND_AFTER_CHANGE_TICKS,
                    );
                    assert!(
                        sent.len() >= 2,
                        "period {period}, id {id}, change on {last_change}: sent on {sent:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn still_entities_are_refreshed() {
        let mut tracker = SyncChangeTracker::default();
        tracker.record_change(7, 0);
        let start = SEND_AFTER_CHANGE_TICKS;
        let sent = sent_ticks(&tracker, 7, 1, start..start + 4 * REFRESH_TICKS);
        assert_eq!(sent.len(), 4);
        assert!(sent.windows(2).all(|w| w[1] - w[0] == REFRESH_TICKS));
    }

    #[test]
    fn detects_changes() {
        let pos = Pos(Vec3::new(1.0, 2.0, 3.0));
        let vel = Vel(Vec3::new(0.0, 0.0, 0.0));
        let ori = Ori::default();
        let moved = Pos(Vec3::new(1.0, 2.0, 3.5));
        let turned = Ori::default().yawed_left(0.5);

        let same = |p: &Pos, v: Option<&Vel>, o: Option<&Ori>| {
            !physics_changed(
                p,
                v,
                o,
                Some(&Last(pos)),
                Some(&Last(vel)),
                Some(&Last(ori)),
            )
        };
        assert!(same(&pos, Some(&vel), Some(&ori)));
        assert!(same(&pos, None, None));
        assert!(!same(&moved, Some(&vel), Some(&ori)));
        assert!(!same(&pos, Some(&Vel(Vec3::unit_x())), Some(&ori)));
        assert!(!same(&pos, Some(&vel), Some(&turned)));

        // Without a previous value
        assert!(physics_changed(&pos, None, None, None, None, None));
        assert!(physics_changed(
            &pos,
            Some(&vel),
            None,
            Some(&Last(pos)),
            None,
            None
        ));
    }

    #[test]
    fn friction_settles_after_a_few_ticks() {
        let pos = Pos(Vec3::new(15_000.0, 16_000.0, 400.0));
        let changed = |last: Vel, vel: Vel| {
            physics_changed(
                &pos,
                Some(&vel),
                None,
                Some(&Last(pos)),
                Some(&Last(last)),
                None,
            )
        };

        // Friction shrinks the velocity of an entity that stopped walking, and the
        // velocity goes on changing for hundreds of ticks without reaching zero.
        let mut vel = Vel(Vec3::new(3.0, -2.0, 0.0));
        let mut ticks_changed = 0;
        for _ in 0..400 {
            let last = vel;
            vel = Vel(last.0 * 0.72);
            if changed(last, vel) {
                ticks_changed += 1;
            }
        }
        assert!(vel.0 != Vec3::zero());
        assert!(ticks_changed < 30, "changed on {ticks_changed} ticks");

        // Starting to move, or slowing down from a real speed, is a change.
        let still = Vel(Vec3::new(1e-4, 0.0, 0.0));
        let slow = Vel(Vec3::new(0.0, 0.01, 0.0));
        assert!(changed(still, slow));
        assert!(changed(slow, still));
        assert!(!changed(still, Vel(Vec3::zero())));
        assert!(!changed(Vel(Vec3::zero()), still));
    }
}
