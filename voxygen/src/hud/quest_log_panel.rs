use super::{
    MENU_BG, TEXT_COLOR, TEXT_GRAY_COLOR,
    img_ids::Imgs,
    quest_log::{self, QuestIcon, QuestUi, READY_COLOR},
    quest_view::{self, Change, SortKey},
};
use crate::ui::fonts::Fonts;
use client::Client;
use common::{
    comp::{BuffKind, Buffs},
    quest_log::{QuestStatus, QuestSummary, QuestSummaryKind},
    resources::Time,
};
use conrod_core::{
    Color, Colorable, Labelable, Positionable, Sizeable, Widget, WidgetCommon, color,
    widget::{self, Button, DropDownList, Image, Rectangle, Scrollbar, Text, TextEdit},
    widget_ids,
};
use i18n::Localization;
use specs::WorldExt;
use vek::Vec2;

widget_ids! {
    pub struct Ids {
        bg,
        scrollbar,
        empty_text,
        tool_all,
        sort_list,
        sort_dir,
        search_bg,
        search_hint,
        search,
        search_clear,
        toolbar_rule,
        bottom_pad,
        anchors[],
        rows[],
        checkboxes[],
        icons[],
        titles[],
        center_btns[],
        facts[],
        details[],
        abandon,
    }
}

pub struct State {
    ids: Ids,
}

pub enum Event {
    View(Change),
    CenterOn(Vec2<i32>),
}

#[derive(WidgetCommon)]
pub struct QuestLogPanel<'a> {
    client: &'a Client,
    imgs: &'a Imgs,
    fonts: &'a Fonts,
    i18n: &'a Localization,
    quest: QuestUi<'a>,
    #[conrod(common_builder)]
    common: widget::CommonBuilder,
}

impl<'a> QuestLogPanel<'a> {
    pub fn new(
        client: &'a Client,
        imgs: &'a Imgs,
        fonts: &'a Fonts,
        i18n: &'a Localization,
        quest: QuestUi<'a>,
    ) -> Self {
        Self {
            client,
            imgs,
            fonts,
            i18n,
            quest,
            common: widget::CommonBuilder::default(),
        }
    }
}

/// Fixed sort and search bar above the list.
const TOOLBAR_H: f64 = 68.0;
const SEARCH_TOP: f64 = 30.0;
const SEARCH_H: f64 = 26.0;
/// `TextEdit` draws from its top edge; a box one line high, centred in the
/// search field, keeps the text and cursor vertically centred.
const SEARCH_LINE_H: f64 = 16.0;
/// Up to reward, time left and distance.
const FACTS: usize = 3;
const TEXT_X: f64 = 47.0;
/// Room for the centre button and the scrollbar on the right.
const TEXT_RIGHT: f64 = 32.0;
/// Width of the abandon button under an open quest (#11).
const ABANDON_W: f64 = 140.0;
/// Invisible space after the last quest, about one row high.
const GHOST_H: f64 = 34.0;

struct TextStyle<'a> {
    fonts: &'a Fonts,
    parent: widget::Id,
    width: f64,
}

impl TextStyle<'_> {
    fn line<'t>(&self, text: &'t str, size: u32, color: Color) -> Text<'t> {
        Text::new(text)
            .w(self.width)
            .wrap_by_word()
            .parent(self.parent)
            .font_id(self.fonts.cyri.conrod_id)
            .font_size(self.fonts.cyri.scale(size))
            .color(color)
    }
}

impl Widget for QuestLogPanel<'_> {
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
        let log = self.client.quest_log();
        let now = Time(self.client.state().get_time());
        let width = rect.w();

        Rectangle::fill_with([width, rect.h() - TOOLBAR_H], color::TRANSPARENT)
            .mid_bottom_of(id)
            .scroll_kids_vertically()
            .set(state.ids.bg, ui);
        Scrollbar::y_axis(state.ids.bg)
            .thickness(5.0)
            .auto_hide(true)
            .rgba(1.0, 1.0, 1.0, 0.2)
            .set(state.ids.scrollbar, ui);

        if log.is_empty() {
            Text::new(&self.i18n.get_msg("hud-quest_log-empty"))
                .mid_top_with_margin_on(state.ids.bg, 10.0)
                .font_id(self.fonts.cyri.conrod_id)
                .font_size(self.fonts.cyri.scale(14))
                .color(TEXT_COLOR)
                .set(state.ids.empty_text, ui);
            return events;
        }

        let held = quest_log::held_items(self.client);
        let player = self.client.position().map(|p| p.xy());
        let thief = self
            .client
            .state()
            .ecs()
            .read_storage::<Buffs>()
            .get(self.client.entity())
            .is_some_and(|buffs| buffs.contains(BuffKind::Thief));
        let selected = self.quest.view.selected;
        let picked = self.quest.view.focus;
        let details = selected
            .and_then(|id| log.iter().find(|q| q.id == id))
            .map(|q| quest_log::details(q, &held))
            .unwrap_or_default();
        let text_of = |q: &QuestSummary| {
            let place = match &q.kind {
                QuestSummaryKind::Escort { destination }
                | QuestSummaryKind::Courier { destination, .. } => destination.as_deref(),
                QuestSummaryKind::Slay { .. } => None,
            };
            [
                Some(self.i18n.get_content(&q.title())),
                q.giver_name.clone(),
                place.map(str::to_owned),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ")
        };
        let shown = quest_view::visible(log, self.quest.view, text_of, |q, key| {
            quest_view::sort_value(q, key, now, player, &held)
        });
        let n = shown.len();
        if state.ids.rows.len() < n || state.ids.details.len() < details.len() {
            state.update(|s| {
                let id_gen = &mut ui.widget_id_generator();
                s.ids.anchors.resize(n, id_gen);
                s.ids.rows.resize(n, id_gen);
                s.ids.checkboxes.resize(n, id_gen);
                s.ids.icons.resize(n, id_gen);
                s.ids.titles.resize(n, id_gen);
                s.ids.center_btns.resize(n, id_gen);
                s.ids.facts.resize(n * FACTS, id_gen);
                if s.ids.details.len() < details.len() {
                    s.ids.details.resize(details.len(), id_gen);
                }
            });
        }

        let text_w = width - TEXT_X - TEXT_RIGHT;
        let lines = TextStyle {
            fonts: self.fonts,
            parent: state.ids.bg,
            width: text_w,
        };
        let mut last = None;
        for (i, &quest) in shown.iter().enumerate() {
            // A zero-height anchor marks the top of the row; everything in it
            // hangs from it, so the row grows with its text.
            let anchor =
                Rectangle::fill_with([width - 8.0, 0.0], color::TRANSPARENT).parent(state.ids.bg);
            match last {
                None => anchor.top_left_of(state.ids.bg),
                Some(above) => anchor.down_from(above, 4.0).align_left_of(state.ids.bg),
            }
            .set(state.ids.anchors[i], ui);

            let title = self.i18n.get_content(&quest.title());
            lines
                .line(&title, 13, match quest.status {
                    QuestStatus::Active => TEXT_COLOR,
                    QuestStatus::ReadyToClaim => READY_COLOR,
                })
                .top_left_with_margins_on(state.ids.anchors[i], 3.0, TEXT_X)
                .set(state.ids.titles[i], ui);
            let mut bottom = state.ids.titles[i];

            let focus = quest.focus(&held);
            let distance = focus.zip(player).map(|(f, p)| f.as_::<f32>().distance(p));
            for (k, (style, text)) in quest_log::facts(quest, now, distance, thief)
                .iter()
                .enumerate()
            {
                let id = state.ids.facts[i * FACTS + k];
                lines
                    .line(&self.i18n.get_content(text), 12, style.color())
                    .down_from(bottom, 1.0)
                    .align_left_of(state.ids.titles[i])
                    .set(id, ui);
                bottom = id;
            }

            // The clickable row covers the whole block, now that its height
            // is known; the controls drawn after it stay on top.
            let height = match (ui.rect_of(state.ids.anchors[i]), ui.rect_of(bottom)) {
                (Some(top), Some(bottom)) => top.top() - bottom.bottom() + 3.0,
                _ => 30.0,
            };
            let highlight = picked
                .filter(|f| f.id == quest.id)
                .map_or(0.0, |f| quest_view::highlight_alpha(f.since, now.0));
            if Button::new()
                .color(Color::Rgba(1.0, 1.0, 1.0, highlight))
                .hover_color(Color::Rgba(1.0, 1.0, 1.0, 0.05))
                .press_color(Color::Rgba(1.0, 1.0, 1.0, 0.1))
                .parent(state.ids.bg)
                .w_h(width - 8.0, height)
                .top_left_of(state.ids.anchors[i])
                .set(state.ids.rows[i], ui)
                .was_clicked()
            {
                events.push(Event::View(Change::Select(quest.id)));
            }
            last = Some(state.ids.rows[i]);
            // Centre a quest picked on the map, once; the scroll lands next frame.
            if let Some(f) = picked
                && f.id == quest.id
                && !f.scrolled
                && let (Some(row), Some(list)) =
                    (ui.rect_of(state.ids.rows[i]), ui.rect_of(state.ids.bg))
            {
                ui.scroll_widget(state.ids.bg, [
                    0.0,
                    quest_view::scroll_to_center(row.y(), list.y()),
                ]);
                events.push(Event::View(Change::FocusScrolled));
            }

            let (img, hover) = if self.quest.tracking.is_tracked(quest.id) {
                (self.imgs.checkbox_checked, self.imgs.checkbox_checked_mo)
            } else {
                (self.imgs.checkbox, self.imgs.checkbox_mo)
            };
            if Button::image(img)
                .hover_image(hover)
                .w_h(18.0, 18.0)
                .parent(state.ids.bg)
                .top_left_with_margins_on(state.ids.anchors[i], 2.0, 4.0)
                .set(state.ids.checkboxes[i], ui)
                .was_clicked()
            {
                events.push(Event::View(Change::Toggle(quest.id)));
            }

            Image::new(self.quest.img(QuestIcon::of(quest), self.imgs))
                .w_h(16.0, 16.0)
                .parent(state.ids.bg)
                .top_left_with_margins_on(state.ids.anchors[i], 3.0, 26.0)
                .graphics_for(state.ids.rows[i])
                .set(state.ids.icons[i], ui);

            if Button::image(self.imgs.location_marker)
                .w_h(16.0, 16.0)
                .parent(state.ids.bg)
                .top_right_with_margins_on(state.ids.anchors[i], 3.0, 10.0)
                .image_color(Color::Rgba(
                    1.0,
                    1.0,
                    1.0,
                    if focus.is_some() { 1.0 } else { 0.3 },
                ))
                .set(state.ids.center_btns[i], ui)
                .was_clicked()
                && let Some(wpos) = focus
            {
                events.push(Event::CenterOn(wpos));
            }

            if selected == Some(quest.id) {
                for (j, (style, text)) in details.iter().enumerate() {
                    lines
                        .line(&self.i18n.get_content(text), 12, style.color())
                        .down_from(last.unwrap_or(state.ids.rows[i]), 2.0)
                        .align_left_of(state.ids.titles[i])
                        .set(state.ids.details[j], ui);
                    last = Some(state.ids.details[j]);
                }
                // Give up the open quest (#11): one click, no confirmation.
                if Button::new()
                    .label(&self.i18n.get_msg("hud-quest_log-abandon"))
                    .label_font_id(self.fonts.cyri.conrod_id)
                    .label_font_size(self.fonts.cyri.scale(12))
                    .label_color(TEXT_COLOR)
                    .color(Color::Rgba(0.5, 0.1, 0.1, 0.6))
                    .hover_color(Color::Rgba(0.7, 0.15, 0.15, 0.8))
                    .press_color(Color::Rgba(0.4, 0.05, 0.05, 0.9))
                    .w_h(ABANDON_W, 20.0)
                    .parent(state.ids.bg)
                    .down_from(last.unwrap_or(state.ids.rows[i]), 4.0)
                    .align_left_of(state.ids.titles[i])
                    .set(state.ids.abandon, ui)
                    .was_clicked()
                {
                    events.push(Event::View(Change::Abandon(quest.id)));
                }
                last = Some(state.ids.abandon);
            }
        }

        // A ghost row after the last quest keeps it clear of the bottom edge
        // once the list scrolls.
        if let Some(last) = last {
            Rectangle::fill_with([1.0, GHOST_H], color::TRANSPARENT)
                .parent(state.ids.bg)
                .down_from(last, 0.0)
                .set(state.ids.bottom_pad, ui);
        }

        if shown.is_empty() {
            Text::new(&self.i18n.get_msg("hud-quest_log-no_match"))
                .mid_top_with_margin_on(state.ids.bg, 10.0)
                .font_id(self.fonts.cyri.conrod_id)
                .font_size(self.fonts.cyri.scale(14))
                .color(TEXT_COLOR)
                .set(state.ids.empty_text, ui);
        }

        // The bar is drawn last so the open dropdown covers the rows.
        let (img, hover) = if quest_view::all_tracked(&shown, self.quest.tracking) {
            (self.imgs.checkbox_checked, self.imgs.checkbox_checked_mo)
        } else {
            (self.imgs.checkbox, self.imgs.checkbox_mo)
        };
        if Button::image(img)
            .hover_image(hover)
            .w_h(18.0, 18.0)
            .top_left_with_margins_on(id, 3.0, 4.0)
            .set(state.ids.tool_all, ui)
            .was_clicked()
            && !shown.is_empty()
        {
            events.push(Event::View(quest_view::select_all(
                &shown,
                self.quest.tracking,
            )));
        }

        let primary = self.quest.view.primary();
        let labels = [
            "hud-quest_log-sort-default",
            "hud-quest_log-sort-reward",
            "hud-quest_log-sort-time",
            "hud-quest_log-sort-distance",
            "hud-quest_log-sort-kind",
            "hud-quest_log-sort-status",
        ]
        .map(|key| self.i18n.get_msg(key).into_owned());
        let selected = primary.map_or(0, |(key, _)| {
            1 + SortKey::ALL.iter().position(|k| *k == key).unwrap_or(0)
        });
        if let Some(choice) = DropDownList::new(&labels, Some(selected))
            .w_h(150.0, 22.0)
            .color(MENU_BG)
            .label_color(TEXT_COLOR)
            .label_font_id(self.fonts.cyri.conrod_id)
            .label_font_size(self.fonts.cyri.scale(12))
            .right_from(state.ids.tool_all, 6.0)
            .set(state.ids.sort_list, ui)
        {
            let key = choice.checked_sub(1).map(|i| SortKey::ALL[i]);
            events.push(Event::View(Change::Sort(key)));
        }
        if let Some((_, descending)) = primary
            && Button::image(if descending {
                self.imgs.indicator_group_down
            } else {
                self.imgs.indicator_group_up
            })
            .w_h(18.0, 18.0)
            .right_from(state.ids.sort_list, 6.0)
            .set(state.ids.sort_dir, ui)
            .was_clicked()
        {
            events.push(Event::View(Change::FlipDirection));
        }

        let search = &self.quest.view.search;
        Rectangle::fill([width - 8.0, SEARCH_H])
            .hsla(0.0, 0.0, 0.0, 0.5)
            .top_left_with_margins_on(id, SEARCH_TOP, 4.0)
            .set(state.ids.search_bg, ui);
        // A faint rule halfway through the gap sets the bar apart from the list.
        Rectangle::fill([width - 8.0, 1.0])
            .rgba(1.0, 1.0, 1.0, 0.15)
            .top_left_with_margins_on(id, (SEARCH_TOP + SEARCH_H + TOOLBAR_H) / 2.0, 4.0)
            .set(state.ids.toolbar_rule, ui);
        if search.is_empty() {
            Text::new(&self.i18n.get_msg("hud-quest_log-search"))
                .mid_left_with_margin_on(state.ids.search_bg, 5.0)
                .font_id(self.fonts.cyri.conrod_id)
                .font_size(self.fonts.cyri.scale(12))
                .color(TEXT_GRAY_COLOR)
                .graphics_for(state.ids.search)
                .set(state.ids.search_hint, ui);
        }
        if let Some(text) = TextEdit::new(search)
            .w_h(width - 32.0, SEARCH_LINE_H)
            .mid_left_with_margin_on(state.ids.search_bg, 5.0)
            .font_id(self.fonts.cyri.conrod_id)
            .font_size(self.fonts.cyri.scale(12))
            .color(TEXT_COLOR)
            .set(state.ids.search, ui)
        {
            events.push(Event::View(Change::Search(text.replace('\n', ""))));
        }
        if !search.is_empty()
            && Button::image(self.imgs.close_btn)
                .hover_image(self.imgs.close_btn_hover)
                .w_h(12.0, 12.0)
                .mid_right_with_margin_on(state.ids.search_bg, 4.0)
                .set(state.ids.search_clear, ui)
                .was_clicked()
        {
            events.push(Event::View(Change::Search(String::new())));
        }

        events
    }
}
