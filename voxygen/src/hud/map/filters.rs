//! The world map filters as a tree (ferrumland #7): Towns -> each town, and
//! Dungeons -> each dungeon type (with its level) -> each dungeon, and
//! Airships -> each town with a dock (#5).
//!
//! Every box has a value of its own only when it differs from its parent:
//! those "flips" are what the settings keep. Ticking a parent box sets every
//! box below it and forgets their flips. The dock towns are not flips but
//! picks: with none picked every airship route is drawn, else only the legs
//! that leave from or arrive at a picked town.

use common::map::{Marker, MarkerKind};
use std::collections::HashSet;

pub type SiteId = u64;

/// Dungeon types in the order of the tree: by level, then by name. The level
/// is the one the map shows above each dungeon (1 to 6); then the key kept
/// in the settings and the map's name for the type.
pub const DUNGEON_KINDS: [(MarkerKind, u8, &str, &str); 10] = [
    (MarkerKind::Gnarling, 1, "Gnarling", "hud-map-gnarling"),
    (MarkerKind::Adlet, 2, "Adlet", "hud-map-adlet"),
    (MarkerKind::Sahagin, 3, "Sahagin", "hud-map-sahagin"),
    (MarkerKind::Haniwa, 4, "Haniwa", "hud-map-haniwa"),
    (
        MarkerKind::VampireCastle,
        4,
        "VampireCastle",
        "hud-map-vampire_castle",
    ),
    (
        MarkerKind::ChapelSite,
        5,
        "ChapelSite",
        "hud-map-chapel_site",
    ),
    (MarkerKind::Myrmidon, 5, "Myrmidon", "hud-map-myrmidon"),
    (MarkerKind::Cultist, 6, "Cultist", "hud-map-cultist"),
    (MarkerKind::DwarvenMine, 6, "DwarvenMine", "hud-map-df_mine"),
    (
        MarkerKind::Terracotta,
        6,
        "Terracotta",
        "hud-map-terracotta",
    ),
];

/// Index of a dungeon type in [`DUNGEON_KINDS`].
pub fn dungeon_kind(kind: &MarkerKind) -> Option<usize> {
    DUNGEON_KINDS.iter().position(|(k, ..)| k == kind)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Towns,
    Dungeons,
    Airships,
}

/// A box of the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Node {
    Group(Group),
    /// Index in [`DUNGEON_KINDS`].
    Kind(usize),
    Site(SiteId),
    /// A town with an airship dock, by the town's site.
    Dock(SiteId),
}

/// What a box shows: a box whose children differ is ticked but dimmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    On,
    Off,
    Mixed,
}

/// A town or dungeon of the world.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub site: SiteId,
    pub name: String,
    /// `None` for a town, else the index in [`DUNGEON_KINDS`].
    pub kind: Option<usize>,
    /// A town listed under Airships (see [`dock`]).
    pub dock: bool,
}

impl Place {
    fn group(&self) -> Group {
        if self.dock {
            Group::Airships
        } else if self.kind.is_some() {
            Group::Dungeons
        } else {
            Group::Towns
        }
    }

    pub fn node(&self) -> Node {
        if self.dock {
            Node::Dock(self.site)
        } else {
            Node::Site(self.site)
        }
    }
}

/// A town with an airship dock, for the Airships branch.
pub fn dock(site: SiteId, name: String) -> Place {
    Place {
        site,
        name,
        kind: None,
        dock: true,
    }
}

/// The towns and dungeons that have a site, sorted by name.
pub fn places<'a>(
    markers: impl Iterator<Item = &'a Marker>,
    name: impl Fn(&Marker) -> String,
) -> Vec<Place> {
    let mut places = markers
        .filter_map(|m| {
            let kind = match &m.kind {
                MarkerKind::Town => None,
                kind => Some(dungeon_kind(kind)?),
            };
            Some(Place {
                site: m.site?,
                name: name(m),
                kind,
                dock: false,
            })
        })
        .collect::<Vec<_>>();
    places.sort_by(|a, b| a.name.cmp(&b.name).then(a.site.cmp(&b.site)));
    places.dedup_by_key(|p| p.site);
    places
}

/// The filter settings of the tree.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filters {
    pub towns: bool,
    pub dungeons: bool,
    /// Keys of the dungeon types that differ from `dungeons`.
    pub kinds: HashSet<String>,
    /// Places that differ from their parent box.
    pub sites: HashSet<SiteId>,
    pub airships: bool,
    /// The dock towns picked.
    pub docks: HashSet<SiteId>,
}

impl Filters {
    fn group(&self, group: Group) -> bool {
        match group {
            Group::Towns => self.towns,
            Group::Dungeons => self.dungeons,
            Group::Airships => self.airships,
        }
    }

    fn kind(&self, kind: usize) -> bool {
        self.dungeons ^ self.kinds.contains(DUNGEON_KINDS[kind].2)
    }

    fn parent_of(&self, place: &Place) -> bool {
        match place.kind {
            Some(kind) => self.kind(kind),
            None => self.towns,
        }
    }

    pub fn place(&self, place: &Place) -> bool {
        if place.dock {
            self.docks.contains(&place.site)
        } else {
            self.parent_of(place) ^ self.sites.contains(&place.site)
        }
    }

    /// The picked dock towns that are on this world, or `None` when there
    /// are none and every route is drawn.
    pub fn picked_docks(&self, places: &[Place]) -> Option<HashSet<SiteId>> {
        let picked = places
            .iter()
            .filter(|p| p.dock && self.docks.contains(&p.site))
            .map(|p| p.site)
            .collect::<HashSet<_>>();
        (!picked.is_empty()).then_some(picked)
    }

    /// Whether a map marker is shown, or `None` for markers outside the tree.
    pub fn marker(&self, marker: &Marker) -> Option<bool> {
        let parent = match &marker.kind {
            MarkerKind::Town => self.towns,
            kind => self.kind(dungeon_kind(kind)?),
        };
        Some(parent ^ marker.site.is_some_and(|s| self.sites.contains(&s)))
    }

    pub fn check(&self, node: Node, places: &[Place]) -> Check {
        match node {
            Node::Group(Group::Airships) => {
                return if !self.airships {
                    Check::Off
                } else if self.picked_docks(places).is_some() {
                    Check::Mixed
                } else {
                    Check::On
                };
            },
            Node::Dock(site) => {
                return if self.docks.contains(&site) {
                    Check::On
                } else {
                    Check::Off
                };
            },
            _ => {},
        }
        let (own, below): (bool, Vec<bool>) = match node {
            Node::Group(group) => (
                self.group(group),
                places
                    .iter()
                    .filter(|p| p.group() == group)
                    .map(|p| self.place(p))
                    .chain(
                        (group == Group::Dungeons)
                            .then(|| (0..DUNGEON_KINDS.len()).map(|k| self.kind(k)))
                            .into_iter()
                            .flatten(),
                    )
                    .collect(),
            ),
            Node::Kind(kind) => (
                self.kind(kind),
                places
                    .iter()
                    .filter(|p| p.kind == Some(kind))
                    .map(|p| self.place(p))
                    .collect(),
            ),
            Node::Site(_) => (
                places
                    .iter()
                    .find(|p| p.node() == node)
                    .is_some_and(|p| self.place(p)),
                Vec::new(),
            ),
            Node::Dock(_) => unreachable!(),
        };
        if below.iter().any(|b| *b != own) {
            Check::Mixed
        } else if own {
            Check::On
        } else {
            Check::Off
        }
    }

    /// Clicking a box ticks it (or unticks it when it was fully ticked) and
    /// everything below it.
    pub fn toggle(&mut self, node: Node, places: &[Place]) {
        let on = self.check(node, places) != Check::On;
        match node {
            Node::Group(group) => {
                match group {
                    Group::Towns => self.towns = on,
                    Group::Dungeons => {
                        self.dungeons = on;
                        self.kinds.clear();
                    },
                    // Every route again
                    Group::Airships => {
                        self.airships = on;
                        self.docks.clear();
                    },
                }
                // The docks are picks, not flips: `sites` is the towns'
                if group != Group::Airships {
                    self.forget(places.iter().filter(|p| p.group() == group));
                }
            },
            Node::Kind(kind) => {
                let key = DUNGEON_KINDS[kind].2;
                if on == self.dungeons {
                    self.kinds.remove(key);
                } else {
                    self.kinds.insert(key.to_string());
                }
                self.forget(places.iter().filter(|p| p.kind == Some(kind)));
            },
            Node::Site(site) => {
                if let Some(place) = places.iter().find(|p| p.node() == node) {
                    if on == self.parent_of(place) {
                        self.sites.remove(&site);
                    } else {
                        self.sites.insert(site);
                    }
                }
            },
            // Picking a town shows the airships too
            Node::Dock(site) => {
                if !self.docks.remove(&site) {
                    self.docks.insert(site);
                    self.airships = true;
                }
            },
        }
    }

    /// Picking a place from the search ticks its box if it is hidden, as a
    /// click on the box would; a shown place stays as it is.
    pub fn reveal(&mut self, site: SiteId, places: &[Place]) {
        if places
            .iter()
            .any(|p| p.node() == Node::Site(site) && !self.place(p))
        {
            self.toggle(Node::Site(site), places);
        }
    }

    fn forget<'a>(&mut self, places: impl Iterator<Item = &'a Place>) {
        for place in places {
            self.sites.remove(&place.site);
        }
    }
}

/// A line of the tree panel.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub depth: u8,
    pub node: Node,
    /// `Some(open)` when the line has children.
    pub open: Option<bool>,
}

/// The lines of the panel: each open group with its children, and the
/// children of each open dungeon type. Closed groups are left out: their box
/// is in the list above the panel.
pub fn rows(places: &[Place], open: &HashSet<Node>) -> Vec<Row> {
    let mut rows = Vec::new();
    for group in [Group::Towns, Group::Dungeons, Group::Airships] {
        let node = Node::Group(group);
        if !open.contains(&node) {
            continue;
        }
        rows.push(Row {
            depth: 0,
            node,
            open: Some(true),
        });
        match group {
            Group::Towns | Group::Airships => {
                rows.extend(places.iter().filter(|p| p.group() == group).map(|p| Row {
                    depth: 1,
                    node: p.node(),
                    open: None,
                }))
            },
            Group::Dungeons => {
                for kind in 0..DUNGEON_KINDS.len() {
                    let node = Node::Kind(kind);
                    let is_open = open.contains(&node);
                    rows.push(Row {
                        depth: 1,
                        node,
                        open: Some(is_open),
                    });
                    if is_open {
                        rows.extend(places.iter().filter(|p| p.kind == Some(kind)).map(|p| Row {
                            depth: 2,
                            node: Node::Site(p.site),
                            open: None,
                        }));
                    }
                }
            },
        }
    }
    rows
}

/// The lines of the panel while searching (#8): the places whose name holds
/// `query`, under their group and dungeon type. Nothing folds.
pub fn search_rows(places: &[Place], query: &str) -> Vec<Row> {
    let query = query.trim().to_lowercase();
    let found = places
        .iter()
        .filter(|p| p.name.to_lowercase().contains(&query))
        .collect::<Vec<_>>();
    let row = |depth, node| Row {
        depth,
        node,
        open: None,
    };
    let mut rows = Vec::new();
    for group in [Group::Towns, Group::Dungeons, Group::Airships] {
        let in_group = found
            .iter()
            .filter(|p| p.group() == group)
            .collect::<Vec<_>>();
        if in_group.is_empty() {
            continue;
        }
        rows.push(row(0, Node::Group(group)));
        if group == Group::Dungeons {
            for kind in 0..DUNGEON_KINDS.len() {
                let of_kind = in_group.iter().filter(|p| p.kind == Some(kind));
                let mut of_kind = of_kind.peekable();
                if of_kind.peek().is_some() {
                    rows.push(row(1, Node::Kind(kind)));
                    rows.extend(of_kind.map(|p| row(2, p.node())));
                }
            }
        } else {
            rows.extend(in_group.iter().map(|p| row(1, p.node())));
        }
    }
    rows
}

/// conrod's text box always wraps a line too long for it. Where the part of
/// `text` shown in the search box starts: its end, as much as `fits` the
/// box, so the text scrolls inside the box as the player types.
pub fn visible_from(text: &str, fits: impl Fn(&str) -> bool) -> usize {
    text.char_indices()
        .map(|(i, _)| i)
        .find(|i| fits(&text[*i..]))
        .unwrap_or(text.len())
}

/// The whole search once the player edits the part shown from `from`, on a
/// single line.
pub fn edited(text: &str, from: usize, visible: &str) -> String {
    let mut whole = text.get(..from).unwrap_or(text).to_string();
    whole.extend(visible.chars().filter(|c| *c != '\n'));
    whole
}

/// Cuts a name to `max` characters, ending in "..." when cut.
pub fn fit(name: &str, max: usize) -> String {
    if name.chars().count() <= max {
        name.to_string()
    } else {
        name.chars().take(max.saturating_sub(3)).collect::<String>() + "..."
    }
}

#[cfg(test)] mod tests;
