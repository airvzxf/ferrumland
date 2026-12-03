//! What each village trader buys (#26) and what buying from them costs (#28).
//!
//! Every trader sells their stock, but a specialist only buys their own kind
//! of goods: the blacksmith takes weapons, armour, ores and ingots; the
//! alchemist potions and what potions are brewed from; cooks (chefs and
//! farmers) food; the hunter hides, leather and bows; the herbalist plants
//! and flowers. The merchant buys whatever no specialist does. Coins are
//! always taken.
//!
//! Buying costs a multiple of the item's value that grows with its quality
//! ([`buy_markup`]); selling keeps [`Good::sell_discount`].

use crate::{
    comp::item::{ItemDesc, ItemKind, ItemTag, Quality, tool::ToolKind},
    rtsim::Profession,
    trade::Good,
};
use serde::{Deserialize, Serialize};

#[cfg(test)] mod tests;

/// The kind of goods a village trader deals in, taken from their profession.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TraderKind {
    Merchant,
    Blacksmith,
    Alchemist,
    /// Chefs and farmers.
    Cook,
    Hunter,
    Herbalist,
}

/// The traders that only buy their own kind of goods.
const SPECIALISTS: [TraderKind; 5] = [
    TraderKind::Blacksmith,
    TraderKind::Alchemist,
    TraderKind::Cook,
    TraderKind::Hunter,
    TraderKind::Herbalist,
];

const COINS: &str = "common.items.utility.coins";

/// Ingredients of the potion recipes (`recipe_book_manifest.ron`) that are not
/// potions themselves.
const ALCHEMY_INGREDIENTS: [&str; 11] = [
    "common.items.crafting_ing.empty_vial",
    "common.items.crafting_ing.alkahest",
    "common.items.crafting_ing.bloodbag",
    "common.items.crafting_ing.cactus",
    "common.items.crafting_ing.honey",
    "common.items.crafting_ing.living_embers",
    "common.items.crafting_ing.resin",
    "common.items.crafting_ing.animal_misc.icy_fang",
    "common.items.crafting_ing.animal_misc.venom_sac",
    "common.items.crafting_ing.animal_misc.viscous_ooze",
    "common.items.crafting_ing.animal_misc.phoenix_feather",
];

const BLACKSMITH_PREFIXES: [&str; 1] = ["common.items.mineral."];
const ALCHEMIST_PREFIXES: [&str; 1] = ["common.items.consumable."];
const COOK_PREFIXES: [&str; 1] = ["common.items.food."];
const HUNTER_PREFIXES: [&str; 3] = [
    "common.items.crafting_ing.hide.",
    "common.items.crafting_ing.leather.",
    "common.items.crafting_ing.animal_misc.",
];
const HERBALIST_PREFIXES: [&str; 2] = ["common.items.flowers.", "common.items.grasses."];
const HERBALIST_ITEMS: [&str; 3] = [
    "common.items.crafting_ing.cactus",
    "common.items.crafting_ing.cotton_boll",
    "common.items.crafting_ing.twigs",
];

impl TraderKind {
    /// The trader a profession makes, if it trades at all.
    pub fn from_profession(profession: &Profession) -> Option<Self> {
        match profession {
            Profession::Merchant => Some(Self::Merchant),
            Profession::Blacksmith => Some(Self::Blacksmith),
            Profession::Alchemist => Some(Self::Alchemist),
            Profession::Chef | Profession::Farmer => Some(Self::Cook),
            Profession::Hunter => Some(Self::Hunter),
            Profession::Herbalist => Some(Self::Herbalist),
            _ => None,
        }
    }

    /// Whether this trader takes `item` from a player.
    pub fn buys(self, item: &dyn ItemDesc) -> bool {
        let definition = item.item_definition_id();
        let id = definition.itemdef_id().unwrap_or("");
        if id == COINS {
            return true;
        }
        match self {
            Self::Merchant => !SPECIALISTS.iter().any(|kind| kind.specialty(item, id)),
            kind => kind.specialty(item, id),
        }
    }

    /// `id` is the item definition id of `item` (empty for modular items).
    fn specialty(self, item: &dyn ItemDesc, id: &str) -> bool {
        let starts = |prefixes: &[&str]| prefixes.iter().any(|p| id.starts_with(p));
        let weapon = weapon_kind(item);
        match self {
            Self::Merchant => false,
            Self::Blacksmith => {
                matches!(&*item.kind(), ItemKind::Armor(_))
                    || weapon.is_some_and(|kind| kind != ToolKind::Bow)
                    || starts(&BLACKSMITH_PREFIXES)
            },
            Self::Alchemist => {
                item.tags().contains(&ItemTag::Potion)
                    || starts(&ALCHEMIST_PREFIXES)
                    || ALCHEMY_INGREDIENTS.contains(&id)
            },
            Self::Cook => item.tags().contains(&ItemTag::Food) || starts(&COOK_PREFIXES),
            Self::Hunter => weapon == Some(ToolKind::Bow) || starts(&HUNTER_PREFIXES),
            Self::Herbalist => starts(&HERBALIST_PREFIXES) || HERBALIST_ITEMS.contains(&id),
        }
    }
}

/// How many times its value a player pays to buy an item of `good` with this
/// `quality`. Coins are exchanged at their value.
pub fn buy_markup(good: Good, quality: Quality) -> f32 {
    if good == Good::Coin {
        return 1.0;
    }
    match quality {
        Quality::Low => 3.0,
        Quality::Common => 4.0,
        Quality::Moderate => 6.0,
        Quality::High => 8.0,
        Quality::Epic => 10.0,
        Quality::Legendary | Quality::Artifact | Quality::Debug => 12.0,
    }
}

/// The weapon kind of a weapon or weapon part; `None` for anything else,
/// gathering tools and instruments included.
fn weapon_kind(item: &dyn ItemDesc) -> Option<ToolKind> {
    let kind = match &*item.kind() {
        ItemKind::Tool(tool) => tool.kind,
        ItemKind::ModularComponent(component) => component.toolkind()?,
        _ => return None,
    };
    matches!(
        kind,
        ToolKind::Sword
            | ToolKind::Axe
            | ToolKind::Hammer
            | ToolKind::Bow
            | ToolKind::Staff
            | ToolKind::Sceptre
            | ToolKind::Dagger
            | ToolKind::Shield
            | ToolKind::Spear
            | ToolKind::Blowgun
    )
    .then_some(kind)
}
