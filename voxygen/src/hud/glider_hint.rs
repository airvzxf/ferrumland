//! On-screen arrows that help to keep the glider level (#39).
//!
//! The glider stalls past [`STALL_ANGLE`] of angle of attack: the lift drops
//! and it dives. The best glide ratio is around 8 degrees, so the arrows ask
//! for the nose up below [`LOW_ANGLE`], for the nose down above
//! [`HIGH_ANGLE`], and to recover once stalled. Roll levels itself while
//! gliding (`common/src/states/glide.rs`), so there are no side arrows.

use super::{TEXT_COLOR, quest_log};
use crate::ui::fonts::Fonts;
use common::{
    comp::{CharacterState, Fluid, Vel, fluid_dynamics},
    util::Dir,
};
use conrod_core::{
    Color, Colorable, Positionable, Widget, WidgetCommon,
    widget::{self, Text, Triangles, triangles::Triangle},
    widget_ids,
};
use i18n::Localization;
use std::f32::consts::PI;
use vek::Vec2;

/// Angle of attack where the lift model stalls
/// (`fluid_dynamics::lift_coefficient`).
pub const STALL_ANGLE: f32 = PI * 0.1;
/// Below this angle the glider sinks fast: nose up.
pub const LOW_ANGLE: f32 = 4.0 * PI / 180.0;
/// Above this angle the glider is about to stall: nose down.
pub const HIGH_ANGLE: f32 = 14.0 * PI / 180.0;

/// Slower air than this gives no meaningful angle.
const MIN_AIR_SPEED: f32 = 1.0;

/// Which way the player should move the glider's nose.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Hint {
    NoseUp,
    NoseDown,
    /// Past the stall angle: nose down to get the lift back.
    Stall,
}

/// The arrow to show for an angle of attack `aoa` (radians, positive with the
/// nose above the airflow), or `None` while the glide is efficient.
pub fn hint(aoa: f32) -> Option<Hint> {
    if aoa > STALL_ANGLE {
        Some(Hint::Stall)
    } else if aoa > HIGH_ANGLE {
        Some(Hint::NoseDown)
    } else if aoa < LOW_ANGLE {
        Some(Hint::NoseUp)
    } else {
        None
    }
}

/// The glider's angle of attack, as the debug overlay shows it, or `None`
/// when the player isn't gliding or the air barely moves past the wing.
pub fn angle_of_attack(
    state: &CharacterState,
    fluid: Option<Fluid>,
    vel: Option<Vel>,
) -> Option<f32> {
    let CharacterState::Glide(glide) = state else {
        return None;
    };
    let flow = fluid?.relative_flow(&vel?).0;
    let speed = flow.magnitude();
    (speed >= MIN_AIR_SPEED)
        .then(|| fluid_dynamics::angle_of_attack(&glide.ori, &Dir::new(flow / speed)))
}

widget_ids! {
    struct Ids {
        arrow,
        label,
    }
}

/// Draws the arrow of a [`Hint`] next to the crosshair.
#[derive(WidgetCommon)]
pub struct GliderHint<'a> {
    hint: Hint,
    fonts: &'a Fonts,
    i18n: &'a Localization,
    pulse: f32,
    #[conrod(common_builder)]
    common: widget::CommonBuilder,
}

impl<'a> GliderHint<'a> {
    pub fn new(hint: Hint, fonts: &'a Fonts, i18n: &'a Localization, pulse: f32) -> Self {
        Self {
            hint,
            fonts,
            i18n,
            pulse,
            common: widget::CommonBuilder::default(),
        }
    }
}

pub struct State {
    ids: Ids,
}

/// Distance from the screen centre to the arrow.
const OFFSET: f64 = 70.0;
const ARROW: f64 = 14.0;
const HINT_COLOR: Color = Color::Rgba(1.0, 0.85, 0.3, 0.9);

impl Widget for GliderHint<'_> {
    type Event = ();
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
            state, rect, ui, ..
        } = args;
        let (dir, key, color) = match self.hint {
            Hint::NoseUp => (1.0, "hud-glider-nose_up", HINT_COLOR),
            Hint::NoseDown => (-1.0, "hud-glider-nose_down", HINT_COLOR),
            Hint::Stall => {
                let blink = 0.6 + 0.4 * (self.pulse * 6.0).sin().abs();
                (-1.0, "hud-glider-stall", Color::Rgba(1.0, 0.25, 0.2, blink))
            },
        };
        let center = Vec2::new(rect.x(), rect.y() + dir as f64 * OFFSET);
        let [tip, right, notch, left] = quest_log::arrow_points(center, Vec2::new(0.0, dir), ARROW);
        Triangles::single_color(color, [
            Triangle([tip, right, notch]),
            Triangle([tip, notch, left]),
        ])
        .calc_bounding_rect()
        .set(state.ids.arrow, ui);

        let label_y = center.y + dir as f64 * (ARROW + 12.0);
        Text::new(&self.i18n.get_msg(key))
            .x_y(center.x, label_y)
            .font_id(self.fonts.cyri.conrod_id)
            .font_size(self.fonts.cyri.scale(14))
            .color(if self.hint == Hint::Stall {
                color
            } else {
                TEXT_COLOR
            })
            .set(state.ids.label, ui);
    }
}

#[cfg(test)] mod tests;
