//! The panel under the map filters with the open branches of the tree
//! (ferrumland #7).

use super::filters::{self, Check, DUNGEON_KINDS, Filters, Group, Node, Place, SiteId};
use crate::{
    hud::{TEXT_COLOR, TEXT_GRAY_COLOR, img_ids::Imgs},
    ui::fonts::Fonts,
};
use conrod_core::{
    Color, Colorable, Labelable, Positionable, Sizeable, Widget, WidgetCommon, color, text,
    widget::{self, Button, Rectangle, Scrollbar, Text, TextEdit},
    widget_ids,
};
use i18n::Localization;
use std::collections::HashSet;

widget_ids! {
    pub struct Ids {
        search_bg,
        search_hint,
        search,
        search_clear,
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
    /// Where the part of a long search shown in its box started last frame.
    search_from: usize,
}

pub enum Event {
    Toggle(Node),
    /// Open or close a branch.
    Open(Node),
    Search(String),
    /// Centre the map on a place and tick its box if it is hidden
    /// (#8).
    Focus(SiteId),
}

const ROW_H: f64 = 20.0;
const SEARCH_H: f64 = 22.0;
/// `TextEdit` draws from its top edge: one line high keeps it centred.
const SEARCH_LINE_H: f64 = 16.0;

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
    query: &'a str,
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
        query: &'a str,
    ) -> Self {
        Self {
            imgs,
            fonts,
            i18n,
            places,
            filters,
            open,
            query,
            common: widget::CommonBuilder::default(),
        }
    }

    fn name(&self, node: Node) -> String {
        match node {
            Node::Group(Group::Towns) => self.i18n.get_msg("hud-map-towns").into_owned(),
            Node::Group(Group::Dungeons) => self.i18n.get_msg("hud-map-dungeons").into_owned(),
            Node::Group(Group::Airships) => self.i18n.get_msg("hud-map-airships").into_owned(),
            Node::Kind(kind) => {
                let (_, level, _, msg) = DUNGEON_KINDS[kind];
                self.i18n
                    .get_msg_ctx("hud-map-filter-kind", &i18n::fluent_args! {
                        "level" => level,
                        "kind" => self.i18n.get_msg(msg),
                    })
                    .into_owned()
            },
            Node::Site(_) | Node::Dock(_) => self
                .places
                .iter()
                .find(|p| p.node() == node)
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
            search_from: 0,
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
        let searching = !self.query.trim().is_empty();
        let rows = if searching {
            filters::search_rows(self.places, self.query)
        } else {
            filters::rows(self.places, self.open)
        };

        // Search over the towns and dungeons (#8)
        Rectangle::fill([rect.w(), SEARCH_H])
            .hsla(0.0, 0.0, 0.0, 0.5)
            .top_left_of(id)
            .set(state.ids.search_bg, ui);
        if self.query.is_empty() {
            Text::new(&self.i18n.get_msg("hud-map-search"))
                .mid_left_with_margin_on(state.ids.search_bg, 5.0)
                .font_id(self.fonts.cyri.conrod_id)
                .font_size(self.fonts.cyri.scale(12))
                .color(TEXT_GRAY_COLOR)
                .graphics_for(state.ids.search)
                .set(state.ids.search_hint, ui);
        }
        // One line: a long search shows its end and scrolls in the box
        let search_w = rect.w() - 24.0;
        let font_size = self.fonts.cyri.scale(12);
        let from = match ui.fonts.get(self.fonts.cyri.conrod_id) {
            Some(font) => filters::visible_from(self.query, |shown| {
                text::line::width(shown, font, font_size) <= search_w - 4.0
            }),
            None => 0,
        };
        let visible = &self.query[from..];
        let mut search_box = TextEdit::new(visible)
            .w_h(search_w, SEARCH_LINE_H)
            .mid_left_with_margin_on(state.ids.search_bg, 5.0)
            .font_id(self.fonts.cyri.conrod_id)
            .font_size(font_size)
            .color(TEXT_COLOR);
        if from != state.search_from {
            // The text moved under the cursor: put it back at the end
            search_box = search_box.cursor_pos(text::cursor::Index {
                line: 0,
                char: visible.chars().count(),
            });
            state.update(|s| s.search_from = from);
        }
        if let Some(text) = search_box.set(state.ids.search, ui) {
            events.push(Event::Search(filters::edited(self.query, from, &text)));
        }
        if !self.query.is_empty()
            && Button::image(self.imgs.close_btn)
                .hover_image(self.imgs.close_btn_hover)
                .w_h(12.0, 12.0)
                .mid_right_with_margin_on(state.ids.search_bg, 4.0)
                .set(state.ids.search_clear, ui)
                .was_clicked()
        {
            events.push(Event::Search(String::new()));
        }

        Rectangle::fill_with([rect.w(), rect.h() - SEARCH_H - 4.0], color::TRANSPARENT)
            .top_left_with_margins_on(id, SEARCH_H + 4.0, 0.0)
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
            let label = filters::fit(&self.name(row.node), chars);
            let name = Text::new(&label)
                .top_left_with_margins_on(state.ids.bg, y + 3.0, x)
                .font_id(self.fonts.cyri.conrod_id)
                .font_size(self.fonts.cyri.scale(12))
                .color(TEXT_COLOR);
            // A place's name centres the map on it (#8); other names, the
            // dock towns' too, tick their box.
            if let Node::Site(site) = row.node {
                name.set(state.ids.names[i], ui);
                if ui
                    .widget_input(state.ids.names[i])
                    .clicks()
                    .left()
                    .next()
                    .is_some()
                {
                    events.push(Event::Focus(site));
                }
            } else {
                name.graphics_for(state.ids.boxes[i])
                    .set(state.ids.names[i], ui);
            }
        }
        // Space under the last row, so it is not hidden under the edge.
        Rectangle::fill_with([1.0, ROW_H], color::TRANSPARENT)
            .top_left_with_margins_on(state.ids.bg, rows.len() as f64 * ROW_H, 0.0)
            .set(state.ids.bottom_pad, ui);

        events
    }
}
