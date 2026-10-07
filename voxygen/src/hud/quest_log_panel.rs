use super::{
    TEXT_COLOR,
    img_ids::Imgs,
    quest_log::{self, QuestIcon, QuestUi, READY_COLOR},
};
use crate::ui::fonts::Fonts;
use client::Client;
use common::{quest_log::QuestStatus, resources::Time, rtsim::QuestId};
use conrod_core::{
    Color, Colorable, Positionable, Sizeable, Widget, WidgetCommon, color,
    widget::{self, Button, Image, Rectangle, Scrollbar, Text},
    widget_ids,
};
use i18n::Localization;
use vek::Vec2;

widget_ids! {
    pub struct Ids {
        bg,
        scrollbar,
        empty_text,
        bottom_pad,
        anchors[],
        rows[],
        checkboxes[],
        icons[],
        titles[],
        center_btns[],
        facts[],
        details[],
    }
}

pub struct State {
    ids: Ids,
    selected: Option<QuestId>,
}

pub enum Event {
    ToggleTracked(QuestId),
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

/// Up to reward, time left and distance.
const FACTS: usize = 3;
const TEXT_X: f64 = 47.0;
/// Room for the centre button and the scrollbar on the right.
const TEXT_RIGHT: f64 = 32.0;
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
            selected: None,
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

        Rectangle::fill_with(rect.dim(), color::TRANSPARENT)
            .middle_of(id)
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
        let details = state
            .selected
            .and_then(|id| log.iter().find(|q| q.id == id))
            .map(|q| quest_log::details(q, &held))
            .unwrap_or_default();
        let n = log.len();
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
        let mut clicked = None;
        for (i, quest) in log.iter().enumerate() {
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
            for (k, (style, text)) in quest_log::facts(quest, now, distance).iter().enumerate() {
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
            if Button::new()
                .color(Color::Rgba(1.0, 1.0, 1.0, 0.0))
                .hover_color(Color::Rgba(1.0, 1.0, 1.0, 0.05))
                .press_color(Color::Rgba(1.0, 1.0, 1.0, 0.1))
                .parent(state.ids.bg)
                .w_h(width - 8.0, height)
                .top_left_of(state.ids.anchors[i])
                .set(state.ids.rows[i], ui)
                .was_clicked()
            {
                clicked = Some(quest.id);
            }
            last = Some(state.ids.rows[i]);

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
                events.push(Event::ToggleTracked(quest.id));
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

            if state.selected == Some(quest.id) {
                for (j, (style, text)) in details.iter().enumerate() {
                    lines
                        .line(&self.i18n.get_content(text), 12, style.color())
                        .down_from(last.unwrap_or(state.ids.rows[i]), 2.0)
                        .align_left_of(state.ids.titles[i])
                        .set(state.ids.details[j], ui);
                    last = Some(state.ids.details[j]);
                }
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

        if let Some(id) = clicked {
            state.update(|s| s.selected = (s.selected != Some(id)).then_some(id));
        }

        events
    }
}
