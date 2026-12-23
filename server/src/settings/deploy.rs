//! Checks the settings of `deploy/server`. The game does not stop when it
//! cannot read one: it takes the default values, and with them everybody can
//! enter.

use super::{Settings, whitelist::WhitelistRaw};

#[test]
fn new_server_is_closed() {
    let WhitelistRaw::V1(guests) =
        ron::from_str(include_str!("../../../deploy/server/whitelist.ron"))
            .expect("The list of guests must have the format of the game")
    else {
        panic!("The list of guests must have the latest version");
    };

    assert!(!guests.is_empty(), "An empty list lets everybody in");
}

#[test]
fn game_settings_are_read() {
    let file = include_str!("../../../deploy/server/game-settings.ron");
    let settings = ron::from_str::<Settings>(file).expect("The game must be able to read them");

    assert!(
        settings.auth_server_address.is_some(),
        "Without accounts, a guest is whoever writes their name"
    );

    // The game ignores the names that it does not know.
    let keys = |text: &str| match ron::from_str(text) {
        Ok(ron::Value::Map(map)) => map.keys().cloned().collect::<Vec<_>>(),
        other => panic!("Not a list of settings: {other:?}"),
    };
    let known = keys(&ron::to_string(&Settings::default()).unwrap());
    for key in keys(file) {
        assert!(known.contains(&key), "The game has no setting {key:?}");
    }
}
