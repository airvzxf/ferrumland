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
        rows[],
        checkboxes[],
        icons[],
        titles[],
        center_btns[],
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

const ROW_H: f64 = 30.0;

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
        let detail_lines = state
            .selected
            .and_then(|id| log.iter().find(|q| q.id == id))
            .map(|q| {
                let mut lines = q.detail_lines(now);
                // The phase goes right before the status line.
                if let Some(phase) = q.phase_text(&held) {
                    lines.insert(lines.len() - 1, phase);
                }
                lines
            })
            .unwrap_or_default();
        state.update(|s| {
            let id_gen = &mut ui.widget_id_generator();
            s.ids.rows.resize(log.len(), id_gen);
            s.ids.checkboxes.resize(log.len(), id_gen);
            s.ids.icons.resize(log.len(), id_gen);
            s.ids.titles.resize(log.len(), id_gen);
            s.ids.center_btns.resize(log.len(), id_gen);
            if s.ids.details.len() < detail_lines.len() {
                s.ids.details.resize(detail_lines.len(), id_gen);
            }
        });

        let mut last = None;
        let mut clicked = None;
        for (i, quest) in log.iter().enumerate() {
            let row = Button::new()
                .color(Color::Rgba(1.0, 1.0, 1.0, 0.0))
                .hover_color(Color::Rgba(1.0, 1.0, 1.0, 0.05))
                .press_color(Color::Rgba(1.0, 1.0, 1.0, 0.1))
                .parent(state.ids.bg)
                .w_h(width - 8.0, ROW_H);
            let row = match last {
                None => row.top_left_with_margins_on(state.ids.bg, 0.0, 0.0),
                Some(above) => row.down_from(above, 2.0).align_left_of(state.ids.rows[0]),
            };
            if row.set(state.ids.rows[i], ui).was_clicked() {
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
                .mid_left_with_margin_on(state.ids.rows[i], 4.0)
                .set(state.ids.checkboxes[i], ui)
                .was_clicked()
            {
                events.push(Event::ToggleTracked(quest.id));
            }

            let focus = quest.focus(&held);
            if Button::image(self.imgs.location_marker)
                .w_h(16.0, 16.0)
                .mid_right_with_margin_on(state.ids.rows[i], 6.0)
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

            Image::new(self.quest.img(QuestIcon::of(quest), self.imgs))
                .w_h(16.0, 16.0)
                .right_from(state.ids.checkboxes[i], 5.0)
                .align_middle_y_of(state.ids.rows[i])
                .graphics_for(state.ids.rows[i])
                .set(state.ids.icons[i], ui);

            Text::new(&self.i18n.get_content(&quest.title()))
                .right_from(state.ids.icons[i], 5.0)
                .align_middle_y_of(state.ids.rows[i])
                .w(width - 90.0)
                .wrap_by_word()
                .graphics_for(state.ids.rows[i])
                .font_id(self.fonts.cyri.conrod_id)
                .font_size(self.fonts.cyri.scale(13))
                .color(match quest.status {
                    QuestStatus::Active => TEXT_COLOR,
                    QuestStatus::ReadyToClaim => READY_COLOR,
                })
                .set(state.ids.titles[i], ui);

            if state.selected == Some(quest.id) {
                for (j, line) in detail_lines.iter().enumerate().skip(1) {
                    Text::new(&self.i18n.get_content(line))
                        .parent(state.ids.bg)
                        .down_from(last.unwrap_or(state.ids.rows[i]), 2.0)
                        .align_left_of(state.ids.titles[i])
                        .w(width - 40.0)
                        .wrap_by_word()
                        .font_id(self.fonts.cyri.conrod_id)
                        .font_size(self.fonts.cyri.scale(12))
                        .color(TEXT_COLOR)
                        .set(state.ids.details[j], ui);
                    last = Some(state.ids.details[j]);
                }
            }
        }

        // Keeps the last line clear of the scroll area's bottom edge.
        if let Some(last) = last {
            Rectangle::fill_with([1.0, 8.0], color::TRANSPARENT)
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
