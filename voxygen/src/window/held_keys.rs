//! Releases the keys that are still held when the window loses focus.
//!
//! On Wayland the key release goes to whichever window has the focus by then,
//! so after an Alt+Tab the game never hears that Alt was released.

use super::Event;
use crate::{game_input::GameInput, ui};
use conrod_core::{
    event::Input,
    input::{Button, Key},
};
use hashbrown::HashSet;

/// The game inputs held down with the keyboard
#[derive(Default)]
pub struct HeldKeys(HashSet<GameInput>);

impl HeldKeys {
    pub fn update(&mut self, input: GameInput, pressed: bool) {
        if pressed {
            self.0.insert(input);
        } else {
            self.0.remove(&input);
        }
    }

    /// The events for losing the focus, including [`Event::Focused`] itself
    pub fn focus_lost(&mut self) -> impl Iterator<Item = Event> + '_ {
        self.0
            .drain()
            .map(|input| Event::InputUpdate(input, false))
            // The HUD ignores keys while the cursor is grabbed, and this ungrabs it
            .chain([Event::Focused(false)])
            // The UI keeps its own modifiers, so a stuck Alt would turn Shift+click into
            // Alt+Shift+click
            .chain(
                [Key::RShift, Key::RCtrl, Key::RAlt]
                    .map(|key| Event::Ui(ui::Event(Input::Release(Button::Keyboard(key))))),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use conrod_core::{UiBuilder, input::keyboard::ModifierKey};

    fn released(held: &mut HeldKeys) -> Vec<GameInput> {
        held.focus_lost()
            .filter_map(|event| match event {
                Event::InputUpdate(input, false) => Some(input),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn focus_lost_releases_held_inputs_once() {
        let mut held = HeldKeys::default();
        held.update(GameInput::Block, true);
        held.update(GameInput::Jump, true);
        held.update(GameInput::Jump, false);

        assert_eq!(released(&mut held), [GameInput::Block]);
        assert_eq!(released(&mut held), []);
    }

    #[test]
    fn focus_lost_clears_ui_modifiers() {
        let mut ui = UiBuilder::new([100.0, 100.0]).build();
        ui.handle_event(Input::Press(Button::Keyboard(Key::RAlt)));
        assert_eq!(ui.global_input().current.modifiers, ModifierKey::ALT);

        for event in HeldKeys::default().focus_lost() {
            if let Event::Ui(event) = event {
                ui.handle_event(event.0);
            }
        }
        ui.handle_event(Input::Press(Button::Keyboard(Key::RShift)));
        assert_eq!(ui.global_input().current.modifiers, ModifierKey::SHIFT);
    }
}
