use super::*;
use vek::Vec2;

const GNARLING: usize = 0;
const TERRACOTTA: usize = 9;

fn town(site: SiteId, name: &str) -> Place {
    Place {
        site,
        name: name.into(),
        kind: None,
        dock: false,
    }
}

fn dungeon(site: SiteId, name: &str, kind: usize) -> Place {
    Place {
        site,
        name: name.into(),
        kind: Some(kind),
        dock: false,
    }
}

fn world() -> Vec<Place> {
    vec![
        town(1, "Ashby"),
        town(2, "Brook"),
        dungeon(10, "Gnarl Den", GNARLING),
        dungeon(11, "Gnarl Hold", GNARLING),
        dungeon(20, "Clay Tomb", TERRACOTTA),
    ]
}

fn all_on() -> Filters {
    Filters {
        towns: true,
        dungeons: true,
        ..Default::default()
    }
}

fn shown(filters: &Filters, places: &[Place]) -> Vec<SiteId> {
    places
        .iter()
        .filter(|p| filters.place(p))
        .map(|p| p.site)
        .collect()
}

#[test]
fn dungeon_types_go_by_level() {
    let levels = DUNGEON_KINDS
        .iter()
        .map(|(_, l, ..)| *l)
        .collect::<Vec<_>>();
    let mut sorted = levels.clone();
    sorted.sort();
    assert_eq!(levels, sorted);
    assert_eq!(DUNGEON_KINDS[GNARLING].0, MarkerKind::Gnarling);
    assert_eq!(DUNGEON_KINDS[TERRACOTTA].0, MarkerKind::Terracotta);
}

#[test]
fn only_level_1_dungeons() {
    let places = world();
    let mut f = all_on();
    f.toggle(Node::Group(Group::Dungeons), &places);
    f.toggle(Node::Kind(GNARLING), &places);
    assert_eq!(shown(&f, &places), [1, 2, 10, 11]);
    assert_eq!(f.check(Node::Group(Group::Dungeons), &places), Check::Mixed);
    assert_eq!(f.check(Node::Kind(GNARLING), &places), Check::On);
    assert_eq!(f.check(Node::Kind(TERRACOTTA), &places), Check::Off);
}

#[test]
fn level_1_dungeons_and_one_of_level_6() {
    let places = world();
    let mut f = all_on();
    f.toggle(Node::Group(Group::Dungeons), &places);
    f.toggle(Node::Kind(GNARLING), &places);
    f.toggle(Node::Site(20), &places);
    assert_eq!(shown(&f, &places), [1, 2, 10, 11, 20]);
    assert_eq!(f.check(Node::Kind(TERRACOTTA), &places), Check::Mixed);
}

#[test]
fn a_parent_box_sets_every_box_below_it() {
    let places = world();
    let mut f = all_on();
    f.toggle(Node::Site(10), &places);
    f.toggle(Node::Kind(TERRACOTTA), &places);
    // Mixed: one click ticks everything again and forgets the exceptions
    f.toggle(Node::Group(Group::Dungeons), &places);
    assert_eq!(f, all_on());
    // Fully ticked: one click unticks everything
    f.toggle(Node::Group(Group::Dungeons), &places);
    assert_eq!(shown(&f, &places), [1, 2]);
    assert!(f.kinds.is_empty() && f.sites.is_empty());
}

#[test]
fn a_town_can_be_hidden_alone() {
    let places = world();
    let mut f = all_on();
    f.toggle(Node::Site(2), &places);
    assert_eq!(shown(&f, &places), [1, 10, 11, 20]);
    assert_eq!(f.check(Node::Group(Group::Towns), &places), Check::Mixed);
    // Ticking it again forgets the exception
    f.toggle(Node::Site(2), &places);
    assert_eq!(f, all_on());
}

#[test]
fn map_markers_follow_the_tree() {
    let places = world();
    let mut f = all_on();
    f.toggle(Node::Kind(GNARLING), &places);
    let marker = |kind, site| Marker::at(Vec2::zero()).with_kind(kind).with_site_id(site);
    assert_eq!(f.marker(&marker(MarkerKind::Gnarling, 10)), Some(false));
    assert_eq!(f.marker(&marker(MarkerKind::Terracotta, 20)), Some(true));
    assert_eq!(f.marker(&marker(MarkerKind::Town, 1)), Some(true));
    assert_eq!(f.marker(&marker(MarkerKind::Cave, 30)), None);
}

#[test]
fn places_are_towns_and_dungeons_with_a_site_by_name() {
    let markers = [
        Marker::at(Vec2::zero())
            .with_kind(MarkerKind::Town)
            .with_site_id(2),
        Marker::at(Vec2::zero())
            .with_kind(MarkerKind::Cave)
            .with_site_id(3),
        Marker::at(Vec2::zero())
            .with_kind(MarkerKind::Terracotta)
            .with_site_id(1),
        Marker::at(Vec2::zero()).with_kind(MarkerKind::Town),
    ];
    let places = places(markers.iter(), |m| format!("site {:?}", m.site));
    assert_eq!(places, [
        dungeon(1, "site Some(1)", TERRACOTTA),
        town(2, "site Some(2)"),
    ]);
}

#[test]
fn closed_groups_stay_out_of_the_panel() {
    let places = world();
    assert!(rows(&places, &HashSet::new()).is_empty());
    let open = HashSet::from([Node::Group(Group::Towns)]);
    let nodes = rows(&places, &open)
        .into_iter()
        .map(|r| (r.depth, r.node))
        .collect::<Vec<_>>();
    assert_eq!(nodes, [
        (0, Node::Group(Group::Towns)),
        (1, Node::Site(1)),
        (1, Node::Site(2)),
    ]);
}

#[test]
fn an_open_dungeon_type_lists_its_dungeons() {
    let places = world();
    let open = HashSet::from([Node::Group(Group::Dungeons), Node::Kind(GNARLING)]);
    let rows = rows(&places, &open);
    assert_eq!(rows.len(), 1 + DUNGEON_KINDS.len() + 2);
    assert_eq!(rows[1].open, Some(true));
    assert_eq!((rows[2].depth, rows[2].node), (2, Node::Site(10)));
    assert_eq!(rows[4].open, Some(false));
}

#[test]
fn long_names_are_cut() {
    assert_eq!(fit("Brook", 8), "Brook");
    assert_eq!(fit("Gnarling Fortress", 8), "Gnarl...");
}

#[test]
fn a_search_keeps_the_matching_places_under_their_branches() {
    let places = world();
    let nodes = search_rows(&places, "  GNARL ")
        .into_iter()
        .map(|r| (r.depth, r.node, r.open))
        .collect::<Vec<_>>();
    assert_eq!(nodes, [
        (0, Node::Group(Group::Dungeons), None),
        (1, Node::Kind(GNARLING), None),
        (2, Node::Site(10), None),
        (2, Node::Site(11), None),
    ]);
}

#[test]
fn a_search_finds_towns_and_dungeons_alike() {
    let places = world();
    let sites = search_rows(&places, "b")
        .into_iter()
        .filter_map(|r| match r.node {
            Node::Site(s) => Some(s),
            _ => None,
        })
        .collect::<Vec<_>>();
    // Ashby, Brook and Clay Tomb
    assert_eq!(sites, [1, 2, 20]);
    assert!(search_rows(&places, "zzz").is_empty());
}

fn gnarl_den() -> Marker {
    Marker::at(Vec2::zero())
        .with_kind(MarkerKind::Gnarling)
        .with_site_id(10)
}

#[test]
fn focusing_a_hidden_place_ticks_its_box() {
    let places = world();
    let mut f = all_on();
    f.dungeons = false;
    assert_eq!(f.marker(&gnarl_den()), Some(false));
    f.reveal(10, &places);
    assert_eq!(f.marker(&gnarl_den()), Some(true));
    assert_eq!(f.check(Node::Site(10), &places), Check::On);
    // Only that place: the other dungeons stay hidden
    assert_eq!(shown(&f, &places), vec![1, 2, 10]);
}

#[test]
fn focusing_a_shown_place_changes_nothing() {
    let places = world();
    let mut f = all_on();
    f.reveal(10, &places);
    assert_eq!(f, all_on());
}

#[test]
fn a_focused_place_hides_again_when_its_box_is_unticked() {
    let places = world();
    let mut f = all_on();
    f.dungeons = false;
    f.reveal(10, &places);
    f.toggle(Node::Site(10), &places);
    assert_eq!(f.marker(&gnarl_den()), Some(false));
}

#[test]
fn unticking_and_ticking_the_group_puts_a_focused_place_with_the_rest() {
    let places = world();
    let mut f = all_on();
    f.dungeons = false;
    f.reveal(10, &places);
    // The group is mixed: the first click ticks everything, the second
    // unticks everything
    f.toggle(Node::Group(Group::Dungeons), &places);
    f.toggle(Node::Group(Group::Dungeons), &places);
    assert_eq!(f.marker(&gnarl_den()), Some(false));
    assert!(f.sites.is_empty());
    f.toggle(Node::Group(Group::Dungeons), &places);
    assert_eq!(f.marker(&gnarl_den()), Some(true));
}

/// A box 10 characters wide.
fn ten(text: &str) -> bool { text.chars().count() <= 10 }

#[test]
fn a_long_search_shows_its_end_as_long_as_it_fits() {
    assert_eq!(visible_from("Ashby", ten), 0);
    let text = "Gnarling Fortification";
    let from = visible_from(text, ten);
    assert_eq!(&text[from..], "tification");
    let text = "Fortaleza élégante";
    assert!(text.is_char_boundary(visible_from(text, ten)));
}

#[test]
fn typing_in_the_visible_part_keeps_the_hidden_start_on_one_line() {
    let text = "Gnarling Fortification";
    let from = visible_from(text, ten);
    assert_eq!(edited(text, from, "tifications"), "Gnarling Fortifications");
    assert_eq!(edited("Ash", 0, "Ash\n"), "Ash");
}

fn with_docks() -> Vec<Place> {
    let mut places = world();
    places.push(dock(1, "Ashby".into()));
    places.push(dock(3, "Cove".into()));
    places
}

fn airships_on() -> Filters {
    Filters {
        airships: true,
        ..all_on()
    }
}

#[test]
fn with_no_dock_picked_the_airships_box_is_ticked() {
    let places = with_docks();
    let f = airships_on();
    assert_eq!(f.check(Node::Group(Group::Airships), &places), Check::On);
    assert_eq!(f.check(Node::Dock(1), &places), Check::Off);
    assert_eq!(f.picked_docks(&places), None);
}

#[test]
fn picking_a_dock_dims_the_airships_box_and_leaves_the_town_alone() {
    let places = with_docks();
    let mut f = airships_on();
    f.toggle(Node::Dock(1), &places);
    assert_eq!(f.check(Node::Dock(1), &places), Check::On);
    assert_eq!(f.check(Node::Group(Group::Airships), &places), Check::Mixed);
    assert_eq!(f.picked_docks(&places), Some([1].into_iter().collect()));
    // The town of the same site keeps its own box
    assert_eq!(f.check(Node::Site(1), &places), Check::On);
    assert_eq!(f.check(Node::Group(Group::Towns), &places), Check::On);
    f.toggle(Node::Dock(1), &places);
    assert_eq!(f.picked_docks(&places), None);
}

#[test]
fn picking_a_dock_with_airships_hidden_shows_them() {
    let places = with_docks();
    let mut f = all_on();
    assert_eq!(f.check(Node::Group(Group::Airships), &places), Check::Off);
    f.toggle(Node::Dock(3), &places);
    assert!(f.airships);
    assert_eq!(f.check(Node::Group(Group::Airships), &places), Check::Mixed);
}

#[test]
fn ticking_the_airships_box_drops_the_picks_but_not_the_town_flips() {
    let places = with_docks();
    let mut f = airships_on();
    f.toggle(Node::Site(1), &places);
    f.toggle(Node::Dock(1), &places);
    f.toggle(Node::Group(Group::Airships), &places);
    assert!(f.airships && f.docks.is_empty());
    assert_eq!(f.check(Node::Site(1), &places), Check::Off);
    f.toggle(Node::Group(Group::Airships), &places);
    assert!(!f.airships);
}

#[test]
fn a_saved_pick_of_another_world_does_not_hide_the_routes() {
    let places = with_docks();
    let f = Filters {
        docks: [77].into_iter().collect(),
        ..airships_on()
    };
    assert_eq!(f.picked_docks(&places), None);
    assert_eq!(f.check(Node::Group(Group::Airships), &places), Check::On);
}

#[test]
fn the_airships_branch_lists_the_dock_towns() {
    let places = with_docks();
    let open = [Node::Group(Group::Airships)].into_iter().collect();
    let nodes = rows(&places, &open)
        .into_iter()
        .map(|r| r.node)
        .collect::<Vec<_>>();
    assert_eq!(nodes, vec![
        Node::Group(Group::Airships),
        Node::Dock(1),
        Node::Dock(3),
    ]);
    let found = search_rows(&places, "ash")
        .into_iter()
        .map(|r| r.node)
        .collect::<Vec<_>>();
    assert_eq!(found, vec![
        Node::Group(Group::Towns),
        Node::Site(1),
        Node::Group(Group::Airships),
        Node::Dock(1),
    ]);
}
