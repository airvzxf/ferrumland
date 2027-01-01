//! Checks the settings of `deploy/server`. The game does not stop when it
//! cannot read one: it takes the default values, and with them everybody can
//! enter.

use super::{
    ServerBattleMode, Settings, server_description::ServerDescriptionRaw, whitelist::WhitelistRaw,
};
use censor::Censor;
use common::resources::BattleMode;
use std::path::Path;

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

/// The game only trusts this address, and compares it letter by letter.
#[test]
fn accounts_are_the_ones_of_the_game() {
    let file = include_str!("../../../deploy/server/game-settings.ron");
    let settings = ron::from_str::<Settings>(file).unwrap();

    assert_eq!(
        settings.auth_server_address.as_deref(),
        Some(common_base::branding::ACCOUNTS_URL)
    );
}

/// The server is open to strangers, and the game lets them hurt each other by
/// default, also when it does not know a name inside `gameplay`.
#[test]
fn players_choose_if_others_can_hurt_them() {
    let file = include_str!("../../../deploy/server/game-settings.ron");
    let settings = ron::from_str::<Settings>(file).unwrap();

    assert!(matches!(
        settings.gameplay.battle_mode,
        ServerBattleMode::PerPlayer {
            default: BattleMode::PvE
        }
    ));
}

#[test]
fn rules_are_the_ones_of_the_accounts() {
    // The words alone, without tags, bullets or line breaks.
    let words = |text: &str| {
        let mut inside_tag = false;
        text.chars()
            .filter(|&c| {
                let is_text = !inside_tag && c != '<';
                inside_tag = c == '<' || (inside_tag && c != '>');
                is_text
            })
            .collect::<String>()
            .split_whitespace()
            .filter(|&word| word != "-")
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let file = include_str!("../../../deploy/server/description.ron");
    let ServerDescriptionRaw::V2(texts) =
        ron::from_str(file).expect("The game must be able to read them")
    else {
        panic!("The description must have the latest version");
    };

    assert!(texts.descriptions.contains_key(&texts.default_locale));
    // The language of the player has to be exactly one of these.
    for (locale, page) in [
        ("en", include_str!("../../../accounts/texts/rules.en.html")),
        ("es", include_str!("../../../accounts/texts/rules.es.html")),
        (
            "es-419",
            include_str!("../../../accounts/texts/rules.es.html"),
        ),
    ] {
        let rules = texts.descriptions[locale].rules.as_deref().unwrap();
        assert_eq!(words(rules), words(page), "{locale}");
    }
}

fn banned_words() -> Vec<String> {
    ron::from_str(include_str!("../../../deploy/banned-words.ron"))
        .expect("The game must be able to read them")
}

#[test]
fn banned_words_can_match() {
    let words = banned_words();

    for word in &words {
        assert!(
            word.len() >= 5 && word.bytes().all(|c| c.is_ascii_lowercase()),
            "The filter would never find {word:?}, or almost always"
        );
        assert_eq!(words.iter().filter(|&other| other == word).count(), 1);
    }
    let censor = Censor::custom(words);
    for text in ["Hijo de puta", "eres un MARICÓN", "n1gg3r", "f-a-g-g-o-t"] {
        assert!(censor.check(text), "{text}");
    }
}

/// The filter ignores spaces, so a short word can be inside innocent texts.
#[test]
fn banned_words_are_not_in_innocent_texts() {
    fn texts(folder: &Path, all: &mut Vec<String>) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                texts(&path, all);
            } else if path.extension().is_some_and(|extension| extension == "ftl") {
                let file = std::fs::read_to_string(path).unwrap();
                all.extend(file.lines().map(str::to_owned));
            }
        }
    }
    let mut all = Vec::new();
    for language in ["en", "es", "es-419"] {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/voxygen/i18n");
        texts(&Path::new(folder).join(language), &mut all);
    }
    assert!(all.len() > 10_000, "Only {} lines", all.len());
    all.extend(
        [
            "Is there a chink in the armor?",
            "I need the grape you found, therapist",
            "Who remembers when tailoring was hard?",
            "Lucky shot! The arctic until dawn",
            "No entro por no saber el camino, qué vehículo tan ridículo",
            "La disputa por la computadora del diputado",
            "Una perra, una zorra y un caballo negro",
            "Nigeria, Pakistán y Montenegro",
        ]
        .map(str::to_owned),
    );

    let censor = Censor::custom(banned_words());
    let refused = all.iter().filter(|text| censor.check(text));
    assert_eq!(refused.collect::<Vec<_>>(), Vec::<&String>::new());
}
