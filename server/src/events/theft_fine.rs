//! The fine a player marked as a thief or wanted pays when they die (#31).

use crate::{client::Client, rtsim::RtSim};
use common::{
    comp::{
        self, Agent, Content, Health, Inventory,
        item::{ItemDesc, ItemI18n, MaterialStatManifest},
    },
    rtsim::{ActorId, ItemResource, NpcAction, SiteId},
    trade::SitePrices,
    uid::Uid,
};
use common_net::msg::ServerGeneral;
use specs::{Entity, LendJoin, ReadStorage, WriteStorage};
use std::num::NonZeroU32;
use vek::Vec3;
use world::IndexOwned;

/// The share of a thief's coins, or of the sale value of their backpack, that
/// dying costs them.
const FINE_SHARE: u64 = 10;

/// The coins fined from a thief with `coins` coins: a tenth, rounded down, and
/// at least one if they have any.
pub(super) fn coin_fine(coins: u64) -> u64 {
    if coins == 0 {
        0
    } else {
        (coins / FINE_SHARE).max(1)
    }
}

/// Picks the items fined from a thief with no coins: from the most valuable
/// down, the units that still fit in a tenth of what the whole backpack sells
/// for. If not even one fits, the fine is a single unit of the cheapest item.
/// `items` holds the unit sale value and the amount of each stack; the
/// result holds the index of each stack and how many units to take from it.
pub(super) fn items_fine(items: &[(f32, u32)]) -> Vec<(usize, u32)> {
    let total: f32 = items
        .iter()
        .map(|(value, amount)| value * *amount as f32)
        .sum();
    let mut left = total / FINE_SHARE as f32;
    let mut order = (0..items.len())
        .filter(|i| items[*i].0 > 0.0)
        .collect::<Vec<_>>();
    order.sort_by(|a, b| items[*b].0.total_cmp(&items[*a].0));
    let mut taken = Vec::new();
    for &i in &order {
        let (value, amount) = items[i];
        let units = ((left / value).floor() as u32).min(amount);
        if units > 0 {
            left -= value * units as f32;
            taken.push((i, units));
        }
    }
    if taken.is_empty()
        && let Some(cheapest) = order.last()
    {
        taken.push((*cheapest, 1));
    }
    taken
}

/// Fines a dead thief, at the prices of the town they stole from, or of the
/// nearest one to `pos` if they only hurt people.
pub(super) fn fine_thief(
    rtsim: &RtSim,
    index: &IndexOwned,
    ability_map: &comp::item::tool::AbilityMap,
    msm: &MaterialStatManifest,
    inventory: Option<&mut Inventory>,
    client: Option<&Client>,
    site: Option<SiteId>,
    pos: Option<Vec3<f32>>,
) {
    let message = inventory
        .and_then(|inventory| {
            let prices = site
                .and_then(|site| site_prices(rtsim, index, site))
                .or_else(|| nearest_prices(rtsim, index, pos?));
            fine(inventory, prices.as_ref(), ability_map, msm)
        })
        .unwrap_or_else(|| Content::localized("theft-forgiven"));

    if let Some(client) = client {
        client.send_fallible(ServerGeneral::server_msg(comp::ChatType::Meta, message));
    }
}

/// Stops the rtsim NPCs that no longer hold a grudge against a forgiven thief
/// from chasing them: drops the thief as their hostile target and the queued
/// orders to attack them, so they do not pick the fight up again later.
///
/// Agents also defend themselves and their friends from whoever last hurt
/// them, for as long as that stays their last health change. An NPC only heals
/// with food or potions, so one without them would attack the thief again the
/// next time it sees them: a forgiving NPC forgets that the thief hurt it.
pub(crate) fn calm_forgiving_npcs(
    rtsim: &RtSim,
    agents: &mut WriteStorage<Agent>,
    healths: &mut WriteStorage<Health>,
    rtsim_actors: &ReadStorage<ActorId>,
    thief_entity: Entity,
    thief: ActorId,
    thief_uid: Option<Uid>,
) {
    let mut npcs = (agents, rtsim_actors, healths.maybe()).lend_join();
    while let Some((agent, npc, health)) = npcs.next() {
        if rtsim.npc_feels(*npc, thief, rtsim::data::Sentiment::NEGATIVE) {
            continue;
        }
        if let Some(mut health) = health
            && thief_uid.is_some_and(|uid| {
                health
                    .last_change
                    .damage_by()
                    .is_some_and(|by| by.uid() == uid)
            })
        {
            health.last_change.by = None;
        }
        if agent
            .target
            .is_some_and(|target| target.hostile && target.target == thief_entity)
        {
            agent.target = None;
        }
        agent
            .rtsim_controller
            .actions
            .retain(|action| !matches!(action, NpcAction::Attack(t) if *t == thief));
    }
}

fn site_prices(rtsim: &RtSim, index: &IndexOwned, site: SiteId) -> Option<SitePrices> {
    let world_site = rtsim.state().data().sites.get(site)?.world_site?;
    Some(
        index
            .sites
            .get(world_site)
            .economy
            .as_ref()?
            .get_site_prices(),
    )
}

fn nearest_prices(rtsim: &RtSim, index: &IndexOwned, pos: Vec3<f32>) -> Option<SitePrices> {
    let pos = pos.xy().as_::<i64>();
    let site = {
        let data = rtsim.state().data();
        data.sites
            .iter()
            .filter(|(_, site)| {
                site.world_site
                    .is_some_and(|site| index.sites.get(site).economy.is_some())
            })
            .min_by_key(|(_, site)| site.wpos.as_::<i64>().distance_squared(pos))
            .map(|(id, _)| id)?
    };
    site_prices(rtsim, index, site)
}

/// Takes the fine out of `inventory`; `None` when there was nothing to take.
fn fine(
    inventory: &mut Inventory,
    prices: Option<&SitePrices>,
    ability_map: &comp::item::tool::AbilityMap,
    msm: &MaterialStatManifest,
) -> Option<Content> {
    let coin = ItemResource::Coin.to_equivalent_item_def();
    let coins = coin_fine(inventory.item_count(&coin));
    if coins > 0 {
        inventory.remove_item_amount(&coin, coins as u32, ability_map, msm)?;
        return Some(Content::localized_with_args("theft-fine-coins", [(
            "amount", coins,
        )]));
    }

    let prices = prices?;
    let stacks = inventory
        .slots_with_id()
        .filter_map(|(slot, item)| {
            let item = item.as_ref()?;
            Some((slot, (prices.sell_value(item)?, item.amount())))
        })
        .collect::<Vec<_>>();
    let values = stacks.iter().map(|(_, stack)| *stack).collect::<Vec<_>>();
    let item_i18n = ItemI18n::new_expect();
    let names = items_fine(&values)
        .into_iter()
        .filter_map(|(i, units)| {
            let item =
                inventory.take_amount(stacks[i].0, NonZeroU32::new(units)?, ability_map, msm)?;
            // One untranslated name would turn the whole message into English.
            #[expect(deprecated)]
            let english = Content::Plain(item.legacy_name().into_owned());
            let name = Content::WithFallback(Box::new(item.i18n(&item_i18n).0), Box::new(english));
            Some(if units > 1 {
                Content::localized("theft-fine-stack")
                    .with_arg("amount", u64::from(units))
                    .with_arg("item", name)
            } else {
                name
            })
        })
        .collect::<Vec<_>>();
    item_list(names)
        .map(|items| Content::localized_with_args("theft-fine-items", [("items", items)]))
}

/// Joins item names into one list that each client reads in its own language.
fn item_list(names: impl IntoIterator<Item = Content>) -> Option<Content> {
    names.into_iter().reduce(|items, item| {
        Content::localized_with_args("theft-fine-list", [("items", items), ("item", item)])
    })
}

#[cfg(test)]
mod tests {
    use super::{coin_fine, item_list, items_fine};
    use common::comp::Content;

    #[test]
    fn coin_fine_is_a_tenth_and_at_least_one() {
        assert_eq!(coin_fine(0), 0);
        assert_eq!(coin_fine(5), 1);
        assert_eq!(coin_fine(19), 1);
        assert_eq!(coin_fine(250), 25);
    }

    /// The backpack sells for 100, so the fine is worth 10: the 30 sword does
    /// not fit, two 4 potions do, and two 1 apples fill the rest.
    #[test]
    fn items_fine_takes_the_most_valuable_that_fit() {
        let items = [(30.0, 1), (4.0, 15), (1.0, 10)];
        assert_eq!(items_fine(&items), vec![(1, 2), (2, 2)]);
    }

    #[test]
    fn items_fine_takes_nothing_from_an_empty_or_worthless_backpack() {
        assert!(items_fine(&[]).is_empty());
        assert!(items_fine(&[(0.0, 3)]).is_empty());
    }

    /// The backpack sells for at most 80, so nothing fits in the tenth.
    #[test]
    fn items_fine_takes_one_of_the_cheapest_when_nothing_fits() {
        assert_eq!(items_fine(&[(50.0, 1)]), vec![(0, 1)]);
        assert_eq!(items_fine(&[(50.0, 1), (10.0, 3), (0.0, 1)]), vec![(1, 1)]);
    }

    #[test]
    fn item_list_nests_one_name_at_a_time() {
        let name = |name: &str| Content::Key(name.to_owned());
        assert_eq!(item_list([]), None);
        assert_eq!(item_list([name("a")]), Some(name("a")));

        let Some(Content::Localized { key, args, .. }) = item_list([name("a"), name("b")]) else {
            panic!("two items must be joined by a localized list");
        };
        assert_eq!(key, "theft-fine-list");
        assert_eq!(args["items"], name("a").into());
        assert_eq!(args["item"], name("b").into());
    }
}
