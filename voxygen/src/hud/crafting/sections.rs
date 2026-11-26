//! Sub-sections of the recipe list by item type, with a header that collapses
//! (#16).

use super::util;
use common::comp::item::{ItemKind, armor::ArmorKind, tool::ToolKind};
use hashbrown::HashSet;
use i18n::Localization;

/// The sub-type of a crafted item: what the item tooltip calls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    /// By piece (head, chest, ...), not by material.
    Armor(ArmorKind),
    /// Weapons by kind, and instruments, throwables, picks, ...
    Tool(ToolKind),
    /// The modular weapon entries and their parts.
    ModularWeapon,
    Glider,
    Lantern,
    Consumable,
    Utility,
    Ingredient,
    Other,
}

/// The section of an item of `kind`.
pub fn section_of(kind: &ItemKind) -> Section {
    match kind {
        ItemKind::Armor(armor) => Section::Armor(armor.kind),
        ItemKind::Tool(tool) => Section::Tool(tool.kind),
        ItemKind::ModularComponent(_) => Section::ModularWeapon,
        ItemKind::Glider => Section::Glider,
        ItemKind::Lantern(_) => Section::Lantern,
        ItemKind::Consumable { .. } => Section::Consumable,
        ItemKind::Utility { .. } => Section::Utility,
        ItemKind::Ingredient { .. } => Section::Ingredient,
        ItemKind::TagExamples { .. } | ItemKind::RecipeGroup { .. } | ItemKind::Quest => {
            Section::Other
        },
    }
}

/// The header text of a section, as the item tooltip names the type.
pub fn label(kind: &ItemKind, section: Section, i18n: &Localization) -> String {
    match (section, kind) {
        (Section::ModularWeapon, _) => i18n.get_msg("hud-crafting-section-modular_weapon"),
        (Section::Tool(_), ItemKind::Tool(tool)) => util::tool_kind(tool, i18n),
        _ => util::kind_text(kind, i18n),
    }
    .into_owned()
}

/// One line of the recipe list.
#[derive(Debug, PartialEq, Eq)]
pub enum Row<T> {
    Header {
        section: Section,
        label: String,
        /// Recipes in the section, also while collapsed.
        count: usize,
        open: bool,
    },
    Item(T),
}

/// The lines of the list for `items`, given in list order (craftable first)
/// with their section and its label. Sections go by label; inside one the
/// order stays. `flat` (the All tab) and a list with a single section show no
/// headers.
pub fn rows<T>(
    items: Vec<(Section, String, T)>,
    collapsed: &HashSet<Section>,
    flat: bool,
) -> Vec<Row<T>> {
    if flat {
        return items
            .into_iter()
            .map(|(_, _, item)| Row::Item(item))
            .collect();
    }
    let mut sections: Vec<(Section, String, Vec<T>)> = Vec::new();
    for (section, label, item) in items {
        match sections.iter_mut().find(|(s, _, _)| *s == section) {
            Some((_, _, items)) => items.push(item),
            None => sections.push((section, label, vec![item])),
        }
    }
    if sections.len() < 2 {
        return sections
            .into_iter()
            .flat_map(|(_, _, items)| items)
            .map(Row::Item)
            .collect();
    }
    // Stable: equal labels keep their first-seen order
    sections.sort_by(|a, b| a.1.cmp(&b.1));
    let mut rows = Vec::new();
    for (section, label, items) in sections {
        let open = !collapsed.contains(&section);
        rows.push(Row::Header {
            section,
            label,
            count: items.len(),
            open,
        });
        if open {
            rows.extend(items.into_iter().map(Row::Item));
        }
    }
    rows
}

/// Collapses an open section or opens a collapsed one.
pub fn toggle(collapsed: &mut HashSet<Section>, section: Section) {
    if !collapsed.remove(&section) {
        collapsed.insert(section);
    }
}

#[cfg(test)] mod tests;
