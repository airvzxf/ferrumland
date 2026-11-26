use super::*;
use common::{
    assets::AssetExt,
    comp::item::{ItemDef, ItemKind, armor::ArmorKind, tool::ToolKind},
};
use std::sync::Arc;

fn kind(id: &str) -> ItemKind { Arc::<ItemDef>::load_expect_cloned(id).kind.clone() }

fn item(section: Section, label: &str, name: &'static str) -> (Section, String, &'static str) {
    (section, label.to_string(), name)
}

fn shown(rows: &[Row<&'static str>]) -> Vec<String> {
    rows.iter()
        .map(|row| match row {
            Row::Header {
                label, count, open, ..
            } => format!("{}{label} ({count})", if *open { "-" } else { "+" }),
            Row::Item(name) => name.to_string(),
        })
        .collect()
}

const HEAD: Section = Section::Armor(ArmorKind::Head);
const FEET: Section = Section::Armor(ArmorKind::Foot);

#[test]
fn armor_is_grouped_by_piece_not_by_material() {
    assert_eq!(
        section_of(&kind("common.items.armor.adventurer.head")),
        HEAD
    );
    assert_eq!(
        section_of(&kind("common.items.armor.adventurer.chest")),
        Section::Armor(ArmorKind::Chest)
    );
}

#[test]
fn utility_splits_instruments_throwables_lanterns_and_tools() {
    assert_eq!(
        section_of(&kind("common.items.tool.instruments.banjo")),
        Section::Tool(ToolKind::Instrument)
    );
    assert_eq!(
        section_of(&kind("common.items.utility.bomb")),
        Section::Tool(ToolKind::Throwable)
    );
    assert_eq!(
        section_of(&kind("common.items.lantern.black_0")),
        Section::Lantern
    );
    assert_eq!(
        section_of(&kind("common.items.utility.collar")),
        Section::Utility
    );
    assert_eq!(
        section_of(&kind("common.items.crafting_ing.bowl")),
        Section::Ingredient
    );
}

#[test]
fn sections_are_sorted_by_name_with_a_header_and_count() {
    let rows = rows(
        vec![
            item(HEAD, "Head", "iron helm"),
            item(FEET, "Feet", "silk boots"),
            item(HEAD, "Head", "leather cap"),
        ],
        &HashSet::new(),
        false,
    );
    assert_eq!(shown(&rows), [
        "-Feet (1)",
        "silk boots",
        "-Head (2)",
        "iron helm",
        "leather cap",
    ]);
}

#[test]
fn craftable_recipes_stay_first_inside_their_section() {
    // The list arrives sorted craftable-first; grouping keeps that order.
    let rows = rows(
        vec![
            item(HEAD, "Head", "craftable helm"),
            item(FEET, "Feet", "craftable boots"),
            item(HEAD, "Head", "greyed helm"),
            item(FEET, "Feet", "greyed boots"),
        ],
        &HashSet::new(),
        false,
    );
    assert_eq!(shown(&rows), [
        "-Feet (2)",
        "craftable boots",
        "greyed boots",
        "-Head (2)",
        "craftable helm",
        "greyed helm",
    ]);
}

#[test]
fn a_collapsed_section_keeps_only_its_header() {
    let collapsed = HashSet::from([HEAD]);
    let rows = rows(
        vec![
            item(HEAD, "Head", "iron helm"),
            item(FEET, "Feet", "silk boots"),
        ],
        &collapsed,
        false,
    );
    assert_eq!(shown(&rows), ["-Feet (1)", "silk boots", "+Head (1)"]);
}

#[test]
fn the_all_tab_stays_a_flat_list() {
    let rows = rows(
        vec![
            item(HEAD, "Head", "iron helm"),
            item(FEET, "Feet", "silk boots"),
        ],
        &HashSet::from([HEAD]),
        true,
    );
    assert_eq!(shown(&rows), ["iron helm", "silk boots"]);
}

#[test]
fn a_tab_with_a_single_section_shows_no_header() {
    let rows = rows(
        vec![
            item(Section::Glider, "Glider", "wings"),
            item(Section::Glider, "Glider", "sail"),
        ],
        &HashSet::new(),
        false,
    );
    assert_eq!(shown(&rows), ["wings", "sail"]);
}

#[test]
fn an_empty_list_has_no_rows() {
    assert!(rows(Vec::<(Section, String, ())>::new(), &HashSet::new(), false).is_empty());
}

#[test]
fn toggling_a_section_collapses_and_expands_it() {
    let mut collapsed = HashSet::new();
    toggle(&mut collapsed, HEAD);
    assert!(collapsed.contains(&HEAD));
    toggle(&mut collapsed, HEAD);
    assert!(collapsed.is_empty());
}

#[test]
fn the_all_tab_keeps_the_craftable_first_order_across_types() {
    let rows = rows(
        vec![
            item(HEAD, "Head", "craftable helm"),
            item(FEET, "Feet", "craftable boots"),
            item(HEAD, "Head", "greyed helm"),
        ],
        &HashSet::new(),
        true,
    );
    assert_eq!(shown(&rows), [
        "craftable helm",
        "craftable boots",
        "greyed helm"
    ]);
}
