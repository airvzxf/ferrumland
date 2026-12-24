//! The names and links that the player sees.
//!
//! Ferrumland is built on Veloren and keeps merging its changes, so the crates
//! and the `VELOREN_*` variables keep their names. Only what the player sees
//! uses the names from here.

/// The name of this game.
pub const GAME_NAME: &str = "Ferrumland";

/// The game that this one is built on.
pub const ORIGINAL_NAME: &str = "Veloren";
pub const ORIGINAL_URL: &str = "https://veloren.net";

/// When this game began to differ from Veloren. The GPL asks for this date
/// (section 5a).
pub const MODIFIED_SINCE: &str = "2026-09-23";

pub const SOURCE_URL: &str = "https://github.com/airvzxf/ferrumland";
pub const ISSUES_URL: &str = "https://github.com/airvzxf/ferrumland/issues/new";

/// Where players make their accounts. Without a final slash: the game compares
/// the address that a server announces with the trusted ones as plain text.
pub const ACCOUNTS_URL: &str = "https://auth.ferrumland.org";

/// The address of our game server.
pub const GAME_SERVER: &str = "play.ferrumland.org";
