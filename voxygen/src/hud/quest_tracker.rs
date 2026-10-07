use super::{
    TEXT_COLOR,
    img_ids::Imgs,
    quest_log::{self, QuestUi, READY_COLOR},
};
use crate::ui::fonts::Fonts;
use client::Client;
use common::quest_log::QuestStatus;
use conrod_core::{
    Color, Colorable, Positionable, Sizeable, Widget, WidgetCommon, color,
    widget::{self, Image, Rectangle, Text, Triangles, triangles::Triangle},
    widget_ids,
};
use i18n::Localization;
use vek::Vec2;

widget_ids! {
    pub struct Ids {
        bg,
        icons[],
        title_clips[],
        titles[],
        distances[],
        arrows[],
        more,
    }
}

#[derive(WidgetCommon)]
pub struct QuestTracker<'a> {
    client: &'a Client,
    imgs: &'a Imgs,
    fonts: &'a Fonts,
    i18n: &'a Localization,
    quest: QuestUi<'a>,
    yaw: f32,
    max_rows: usize,
    #[conrod(common_builder)]
    common: widget::CommonBuilder,
}

impl<'a> QuestTracker<'a> {
    pub fn new(
        client: &'a Client,
        imgs: &'a Imgs,
        fonts: &'a Fonts,
        i18n: &'a Localization,
        quest: QuestUi<'a>,
        yaw: f32,
        max_rows: usize,
    ) -> Self {
        Self {
            client,
            imgs,
            fonts,
            i18n,
            quest,
            yaw,
            max_rows,
            common: widget::CommonBuilder::default(),
        }
    }
}

pub const WIDTH: f64 = 220.0;
const ROW_H: f64 = 18.0;
const PAD: f64 = 4.0;
const ICON: f64 = 14.0;
const DIST_W: f64 = 46.0;
const ARROW: f64 = 6.0;
const TITLE_W: f64 = WIDTH - 3.0 * PAD - ICON - DIST_W - 2.0 * ARROW - 8.0;

fn styled<'t>(text: Text<'t>, fonts: &Fonts) -> Text<'t> {
    text.font_id(fonts.cyri.conrod_id)
        .font_size(fonts.cyri.scale(12))
}

impl Widget for QuestTracker<'_> {
    type Event = ();
    type State = Ids;
    type Style = ();

    fn init_state(&self, id_gen: widget::id::Generator) -> Self::State { Ids::new(id_gen) }

    fn style(&self) -> Self::Style {}

    fn update(self, args: widget::UpdateArgs<Self>) -> Self::Event {
        let widget::UpdateArgs { id, state, ui, .. } = args;
        let Some(player) = self.client.position() else {
            return;
        };
        let tracker = quest_log::tracker(
            self.client.quest_log(),
            self.quest.tracking,
            &quest_log::held_items(self.client),
            player.xy(),
            self.yaw,
            self.max_rows,
        );
        if tracker.rows.is_empty() {
            return;
        }

        let n = tracker.rows.len();
        let lines = n + usize::from(tracker.more > 0);
        Rectangle::fill_with(
            [WIDTH, lines as f64 * ROW_H + 2.0 * PAD],
            Color::Rgba(0.0, 0.0, 0.0, 0.4),
        )
        .top_left_of(id)
        .set(state.bg, ui);
        let Some(bg) = ui.rect_of(state.bg) else {
            return;
        };

        if state.icons.len() < n {
            state.update(|s| {
                let id_gen = &mut ui.widget_id_generator();
                s.icons.resize(n, id_gen);
                s.title_clips.resize(n, id_gen);
                s.titles.resize(n, id_gen);
                s.distances.resize(n, id_gen);
                s.arrows.resize(n, id_gen);
            });
        }

        for (i, row) in tracker.rows.iter().enumerate() {
            let top = PAD + i as f64 * ROW_H;

            Image::new(self.quest.img(row.icon, self.imgs))
                .w_h(ICON, ICON)
                .top_left_with_margins_on(state.bg, top + (ROW_H - ICON) / 2.0, PAD)
                .set(state.icons[i], ui);

            Rectangle::fill_with([TITLE_W, ROW_H], color::TRANSPARENT)
                .top_left_with_margins_on(state.bg, top, 2.0 * PAD + ICON)
                .crop_kids()
                .set(state.title_clips[i], ui);
            styled(
                Text::new(&self.i18n.get_content(&row.quest.title())),
                self.fonts,
            )
            .mid_left_of(state.title_clips[i])
            .parent(state.title_clips[i])
            .color(match row.quest.status {
                QuestStatus::Active => TEXT_COLOR,
                QuestStatus::ReadyToClaim => READY_COLOR,
            })
            .set(state.titles[i], ui);

            if let Some(distance) = row.distance {
                styled(Text::new(&quest_log::distance_text(distance)), self.fonts)
                    .right_justify()
                    .w(DIST_W)
                    .right_from(state.title_clips[i], 4.0)
                    .align_middle_y_of(state.title_clips[i])
                    .color(TEXT_COLOR)
                    .set(state.distances[i], ui);
            }

            if let Some(dir) = row.direction {
                let center = Vec2::new(bg.right() - PAD - ARROW, bg.top() - top - ROW_H / 2.0);
                let [tip, right, notch, left] = quest_log::arrow_points(center, dir, ARROW);
                Triangles::single_color(TEXT_COLOR, [
                    Triangle([tip, right, notch]),
                    Triangle([tip, notch, left]),
                ])
                .calc_bounding_rect()
                .set(state.arrows[i], ui);
            }
        }

        if tracker.more > 0 {
            styled(
                Text::new(
                    &self
                        .i18n
                        .get_msg_ctx("hud-quest_tracker-more", &i18n::fluent_args! {
                            "count" => tracker.more as u64,
                        }),
                ),
                self.fonts,
            )
            .top_left_with_margins_on(state.bg, PAD + n as f64 * ROW_H, 2.0 * PAD + ICON)
            .color(TEXT_COLOR)
            .set(state.more, ui);
        }
    }
}
