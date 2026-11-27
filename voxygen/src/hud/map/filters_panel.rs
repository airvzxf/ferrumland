//! The panel under the map filters with the open branches of the tree
//! (nemesis #7).

use super::filters::{self, Check, DUNGEON_KINDS, Filters, Group, Node, Place};
use crate::{
    hud::{TEXT_COLOR, img_ids::Imgs},
    ui::fonts::Fonts,
};
use conrod_core::{
    Color, Colorable, Labelable, Positionable, Sizeable, Widget, WidgetCommon, color,
    widget::{self, Button, Rectangle, Scrollbar, Text},
    widget_ids,
};
use i18n::Localization;
use std::collections::HashSet;

widget_ids! {
    pub struct Ids {
        bg,
        scrollbar,
        bottom_pad,
        folds[],
        boxes[],
        names[],
    }
}

pub struct State {
    ids: Ids,
}

pub enum Event {
    Toggle(Node),
    /// Open or close a branch.
    Open(Node),
}

const ROW_H: f64 = 20.0;

/// A box whose children differ is ticked but dimmed.
pub fn check_color(check: Check) -> Color {
    match check {
        Check::Mixed => Color::Rgba(1.0, 1.0, 1.0, 0.45),
        Check::On | Check::Off => Color::Rgba(1.0, 1.0, 1.0, 1.0),
    }
}

pub fn flip_open(open: &mut HashSet<Node>, node: Node) {
    if !open.remove(&node) {
        open.insert(node);
    }
}

const INDENT: f64 = 8.0;
const FOLD_W: f64 = 14.0;
const BOX_W: f64 = 14.0;
/// Room for the scrollbar on the right.
const RIGHT: f64 = 8.0;
/// About how wide a letter of the 12 px font is.
const CHAR_W: f64 = 6.5;

#[derive(WidgetCommon)]
pub struct FiltersPanel<'a> {
    imgs: &'a Imgs,
    fonts: &'a Fonts,
    i18n: &'a Localization,
    places: &'a [Place],
    filters: &'a Filters,
    open: &'a HashSet<Node>,
    #[conrod(common_builder)]
    common: widget::CommonBuilder,
}

impl<'a> FiltersPanel<'a> {
    pub fn new(
        imgs: &'a Imgs,
        fonts: &'a Fonts,
        i18n: &'a Localization,
        places: &'a [Place],
        filters: &'a Filters,
        open: &'a HashSet<Node>,
    ) -> Self {
        Self {
            imgs,
            fonts,
            i18n,
            places,
            filters,
            open,
            common: widget::CommonBuilder::default(),
        }
    }

    fn name(&self, node: Node) -> String {
        match node {
            Node::Group(Group::Towns) => self.i18n.get_msg("hud-map-towns").into_owned(),
            Node::Group(Group::Dungeons) => self.i18n.get_msg("hud-map-dungeons").into_owned(),
            Node::Kind(kind) => {
                let (_, level, _, msg) = DUNGEON_KINDS[kind];
                self.i18n
                    .get_msg_ctx("hud-map-filter-kind", &i18n::fluent_args! {
                        "level" => level,
                        "kind" => self.i18n.get_msg(msg),
                    })
                    .into_owned()
            },
            Node::Site(site) => self
                .places
                .iter()
                .find(|p| p.site == site)
                .map(|p| p.name.clone())
                .unwrap_or_default(),
        }
    }
}

impl Widget for FiltersPanel<'_> {
    type Event = Vec<Event>;
    type State = State;
    type Style = ();

    fn init_state(&self, id_gen: widget::id::Generator) -> Self::State {
        State {
            ids: Ids::new(id_gen),
        }
    }

    fn style(&self) -> Self::Style {}

    fn update(self, args: widget::UpdateArgs<Self>) -> Self::Event {
        let widget::UpdateArgs {
            id,
            state,
            rect,
            ui,
            ..
        } = args;
        let mut events = Vec::new();
        let rows = filters::rows(self.places, self.open);

        Rectangle::fill_with([rect.w(), rect.h()], color::TRANSPARENT)
            .top_left_of(id)
            .scroll_kids_vertically()
            .set(state.ids.bg, ui);
        Scrollbar::y_axis(state.ids.bg)
            .thickness(5.0)
            .auto_hide(true)
            .rgba(1.0, 1.0, 1.0, 0.2)
            .set(state.ids.scrollbar, ui);

        if state.ids.boxes.len() < rows.len() {
            let n = rows.len();
            state.update(|s| {
                let ids = &mut s.ids;
                ids.folds.resize(n, &mut ui.widget_id_generator());
                ids.boxes.resize(n, &mut ui.widget_id_generator());
                ids.names.resize(n, &mut ui.widget_id_generator());
            });
        }

        for (i, row) in rows.iter().enumerate() {
            let y = i as f64 * ROW_H;
            let mut x = row.depth as f64 * INDENT;
            if let Some(open) = row.open {
                if Button::image(self.imgs.nothing)
                    .w_h(FOLD_W, FOLD_W)
                    .top_left_with_margins_on(state.ids.bg, y + 3.0, x)
                    .label(if open { "-" } else { "+" })
                    .label_font_id(self.fonts.cyri.conrod_id)
                    .label_font_size(self.fonts.cyri.scale(14))
                    .label_color(TEXT_COLOR)
                    .set(state.ids.folds[i], ui)
                    .was_clicked()
                {
                    // conrod keeps the scroll of a list that gets too short:
                    // move it to the top before the list shrinks.
                    if open {
                        ui.scroll_widget(state.ids.bg, [0.0, -1.0e6]);
                    }
                    events.push(Event::Open(row.node));
                }
                x += FOLD_W + 2.0;
            }
            let check = self.filters.check(row.node, self.places);
            let (img, hover) = match check {
                Check::Off => (self.imgs.checkbox, self.imgs.checkbox_mo),
                Check::On | Check::Mixed => {
                    (self.imgs.checkbox_checked, self.imgs.checkbox_checked_mo)
                },
            };
            if Button::image(img)
                .hover_image(hover)
                .image_color(check_color(check))
                .w_h(BOX_W, BOX_W)
                .top_left_with_margins_on(state.ids.bg, y + 3.0, x)
                .set(state.ids.boxes[i], ui)
                .was_clicked()
            {
                events.push(Event::Toggle(row.node));
            }
            x += BOX_W + 4.0;
            let chars = ((rect.w() - x - RIGHT) / CHAR_W).max(4.0) as usize;
            Text::new(&filters::fit(&self.name(row.node), chars))
                .top_left_with_margins_on(state.ids.bg, y + 3.0, x)
                .font_id(self.fonts.cyri.conrod_id)
                .font_size(self.fonts.cyri.scale(12))
                .color(TEXT_COLOR)
                .graphics_for(state.ids.boxes[i])
                .set(state.ids.names[i], ui);
        }
        // Space under the last row, so it is not hidden under the edge.
        Rectangle::fill_with([1.0, ROW_H], color::TRANSPARENT)
            .top_left_with_margins_on(state.ids.bg, rows.len() as f64 * ROW_H, 0.0)
            .set(state.ids.bottom_pad, ui);

        events
    }
}
