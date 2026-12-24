//! How many times an address can do something.

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    time::{Duration, Instant},
};

const QUARTER: Duration = Duration::from_secs(15 * 60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// A /48 of IPv6 can have this many times the limit of each of its /64.
const SITE: usize = 4;

/// The limits of the service, each with the time that it looks back. An IPv6
/// address counts by its /64, and by its /48 too.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Calls that check a password or a recovery code, per address.
    pub secrets: (usize, Duration),
    /// Attempts to create an account, valid or not, per address.
    pub attempts: (usize, Duration),
    /// Accounts created, per address.
    pub accounts: (usize, Duration),
    /// Accounts created from all the addresses, in the same time.
    pub accounts_total: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            secrets: (15, QUARTER),
            attempts: (30, QUARTER),
            accounts: (3, DAY),
            accounts_total: 200,
        }
    }
}

/// The address that the limits count for a call.
///
/// Anybody can write the header `X-Real-IP`, so it only counts when the
/// connection comes from this machine: that is the proxy, which overwrites it.
pub fn counted_address(peer: IpAddr, real_ip: Option<&str>) -> IpAddr {
    // An IPv4 address looks like `::ffff:1.2.3.4` when the service listens on IPv6.
    let peer = peer.to_canonical();
    let address = if peer.is_loopback() {
        real_ip
            .and_then(|address| address.trim().parse::<IpAddr>().ok())
            .map_or(Ipv4Addr::LOCALHOST.into(), |address| address.to_canonical())
    } else {
        peer
    };
    match address {
        IpAddr::V4(_) => address,
        // A home gets a whole /64, so its last half tells nothing.
        IpAddr::V6(v6) => first_bits(v6, 64),
    }
}

fn first_bits(address: Ipv6Addr, bits: u32) -> IpAddr {
    Ipv6Addr::from_bits(address.to_bits() & (u128::MAX << (128 - bits))).into()
}

/// The /48 of an IPv6 address. One person can have a whole one, with 65536 of
/// /64.
fn site(address: IpAddr) -> Option<IpAddr> {
    match address {
        IpAddr::V4(_) => None,
        IpAddr::V6(v6) => Some(first_bits(v6, 48)),
    }
}

/// Counts what each address did in the last while.
pub struct Counter {
    max: usize,
    window: Duration,
    /// By what [`counted_address`] gives.
    seen: HashMap<IpAddr, Vec<Instant>>,
    /// The same calls, by /48. Only those of IPv6.
    sites: HashMap<IpAddr, Vec<Instant>>,
}

impl Counter {
    pub fn new((max, window): (usize, Duration)) -> Self {
        Self {
            max,
            window,
            seen: HashMap::new(),
            sites: HashMap::new(),
        }
    }

    pub fn has_room(&self, address: IpAddr, now: Instant) -> bool {
        let site_times = site(address).and_then(|site| self.sites.get(&site));
        self.recent(site_times.into_iter().flatten(), now) < self.max.saturating_mul(SITE)
            && self.recent(self.seen.get(&address).into_iter().flatten(), now) < self.max
    }

    /// Of all the addresses together.
    pub fn total(&self, now: Instant) -> usize { self.recent(self.seen.values().flatten(), now) }

    pub fn add(&mut self, address: IpAddr, now: Instant) {
        if let Some(site) = site(address) {
            self.sites.entry(site).or_default().push(now);
        }
        self.seen.entry(address).or_default().push(now);
    }

    /// Counts a call if it is within the limit, and says whether it was. The
    /// others are not kept, so nobody can fill the memory with them.
    pub fn allow(&mut self, address: IpAddr, now: Instant) -> bool {
        let allowed = self.has_room(address, now);
        if allowed {
            self.add(address, now);
        }
        allowed
    }

    pub fn forget_old(&mut self, now: Instant) {
        for seen in [&mut self.seen, &mut self.sites] {
            seen.retain(|_, times| {
                times.retain(|time| now.duration_since(*time) < self.window);
                !times.is_empty()
            });
        }
    }

    fn recent<'a>(&self, times: impl Iterator<Item = &'a Instant>, now: Instant) -> usize {
        times
            .filter(|time| now.duration_since(**time) < self.window)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counted(peer: &str, real_ip: Option<&str>) -> String {
        counted_address(peer.parse().unwrap(), real_ip).to_string()
    }

    #[test]
    fn the_header_counts_only_from_this_machine() {
        for proxy in ["127.0.0.1", "::1", "::ffff:127.0.0.1"] {
            assert_eq!(counted(proxy, Some("203.0.113.7")), "203.0.113.7");
            assert_eq!(counted(proxy, None), "127.0.0.1");
            assert_eq!(counted(proxy, Some("nonsense")), "127.0.0.1");
        }
        assert_eq!(counted("198.51.100.1", Some("203.0.113.7")), "198.51.100.1");
    }

    #[test]
    fn ipv6_counts_by_its_first_half() {
        assert_eq!(counted("2001:db8:1:2:3:4:5:6", None), "2001:db8:1:2::");
        assert_eq!(
            counted("::1", Some("2001:db8:1:2:ffff::1")),
            "2001:db8:1:2::"
        );
        assert_eq!(counted("2001:db8:1:3::1", None), "2001:db8:1:3::");
        // An IPv4 address written as IPv6 is still that IPv4.
        assert_eq!(counted("::ffff:198.51.100.1", None), "198.51.100.1");
        assert_eq!(counted("::1", Some("::ffff:203.0.113.7")), "203.0.113.7");
    }

    #[test]
    fn counts_and_forgets() {
        let [one, two] = [1, 2].map(|n| IpAddr::from([192, 0, 2, n]));
        let start = Instant::now();
        let later = |seconds| start + Duration::from_secs(seconds);
        let mut counter = Counter::new((2, Duration::from_secs(10)));

        assert!(counter.allow(one, start));
        assert!(counter.allow(one, later(5)));
        assert!(!counter.allow(one, later(9)));
        assert!(counter.allow(two, later(9)));
        assert_eq!(counter.total(later(9)), 3);
        // The first one is old already; the refused one never counted.
        assert!(counter.allow(one, later(10)));
        assert!(!counter.allow(one, later(11)));

        counter.forget_old(later(19));
        assert_eq!(counter.seen.len(), 1);
        assert!(counter.sites.is_empty());
        counter.forget_old(later(20));
        assert!(counter.seen.is_empty());
    }

    #[test]
    fn a_48_has_four_times_the_limit_of_a_64() {
        let address = |site: u16, home: u16| {
            IpAddr::from(Ipv6Addr::new(0x2001, 0xDB8, site, home, 0, 0, 0, 0))
        };
        let start = Instant::now();
        let mut counter = Counter::new((2, Duration::from_secs(10)));
        assert!(counter.allow(address(1, 0), start));
        assert!(counter.allow(address(1, 0), start));
        assert!(!counter.allow(address(1, 0), start));
        // The refused call did not count for its /48: there are 6 places left.
        for home in 1..=6 {
            assert!(counter.allow(address(1, home), start), "{home}");
        }
        for home in 0..100 {
            assert!(!counter.allow(address(1, home), start), "{home}");
        }
        // What is refused adds nothing to the memory.
        assert_eq!((counter.seen.len(), counter.sites.len()), (7, 1));
        assert_eq!(counter.total(start), 8);
        assert!(counter.allow(address(2, 0), start));

        let later = start + Duration::from_secs(10);
        assert!(counter.allow(address(1, 9), later));
        counter.forget_old(later);
        assert_eq!((counter.seen.len(), counter.sites.len()), (1, 1));
    }
}
