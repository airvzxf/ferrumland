//! Game inputs that must not act while a trade window is open.
//!
//! Shift is bound to both sneaking and some movement inputs; while trading,
//! players press it to move stacks, and the character should not react.
//! Sneak and glide already check the trade upstream; this covers the rest.

use crate::game_input::GameInput;

/// Returns `true` when `input` must be ignored because a trade is open.
///
/// Only presses are blocked: a release always goes through, so a key held
/// before the trade opened never stays stuck.
pub fn blocked_while_trading(input: GameInput, pressed: bool, trading: bool) -> bool {
    trading && pressed && matches!(input, GameInput::SwimDown | GameInput::CancelClimb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_shift_actions_while_trading() {
        assert!(blocked_while_trading(GameInput::SwimDown, true, true));
        assert!(blocked_while_trading(GameInput::CancelClimb, true, true));
    }

    #[test]
    fn never_blocks_a_release() {
        assert!(!blocked_while_trading(GameInput::SwimDown, false, true));
        assert!(!blocked_while_trading(GameInput::CancelClimb, false, true));
    }

    #[test]
    fn does_nothing_outside_a_trade() {
        assert!(!blocked_while_trading(GameInput::SwimDown, true, false));
        assert!(!blocked_while_trading(GameInput::CancelClimb, true, false));
    }

    #[test]
    fn leaves_chat_and_other_inputs_alone() {
        assert!(!blocked_while_trading(GameInput::Chat, true, true));
        assert!(!blocked_while_trading(GameInput::Jump, true, true));
    }
}
