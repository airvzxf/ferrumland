//! What this game owes to Veloren: a line under the version in the main menu
//! and the first section of the credits, with the notices that the GPL asks a
//! modified version to show.

use super::Message;
use crate::ui::{
    fonts::IcedFonts as Fonts,
    ice::{Element, IcedRenderer},
};
use common_base::branding::{
    ACCOUNTS_URL, GAME_NAME, MODIFIED_SINCE, ORIGINAL_NAME, ORIGINAL_URL, SOURCE_URL,
};
use i18n::{Localization, LocalizationHandle, REFERENCE_LANG};
use iced::{Column, HorizontalAlignment, Length, Space, Text};

const HEADER_COLOR: iced::Color = iced::Color {
    r: 0.79,
    g: 0.66,
    b: 0.55,
    a: 1.0,
};

/// The paragraphs of the credits section, in order.
const NOTICES: [&str; 5] = [
    "origin-modified",
    "origin-copyright",
    "origin-license",
    "origin-source",
    "origin-accounts",
];

/// The text in the player's language or, if it has none, in English, even when
/// the player has turned the English fallback off: these notices must be read.
fn text(i18n: &Localization, key: &str) -> String {
    let args = i18n::fluent_args! {
        "game" => GAME_NAME,
        "original" => ORIGINAL_NAME,
        "original_url" => ORIGINAL_URL,
        "since" => MODIFIED_SINCE,
        "source_url" => SOURCE_URL,
        "accounts_url" => ACCOUNTS_URL,
    };
    i18n.try_msg_ctx(key, &args)
        .unwrap_or_else(|| {
            LocalizationHandle::load_expect(REFERENCE_LANG)
                .read()
                .get_msg_ctx(key, &args)
        })
        .into_owned()
}

fn centered(text: String, fonts: &Fonts, size: u16) -> Text<IcedRenderer> {
    Text::new(text)
        .font(fonts.cyri.id)
        .size(fonts.cyri.scale(size))
        .width(Length::Fill)
        .horizontal_alignment(HorizontalAlignment::Center)
}

/// The line under the version in the main menu.
pub(super) fn tagline<'a>(fonts: &Fonts, i18n: &Localization) -> Element<'a, Message> {
    centered(text(i18n, "origin-tagline"), fonts, 14).into()
}

/// The first section of the credits.
pub(super) fn credits_section<'a>(fonts: &Fonts, i18n: &Localization) -> Element<'a, Message> {
    let header = centered(text(i18n, "origin-header"), fonts, 30)
        .color(HEADER_COLOR)
        .into();
    let notices = NOTICES
        .iter()
        .map(|key| centered(text(i18n, key), fonts, 23).into());

    Column::with_children(
        core::iter::once(header)
            .chain(notices)
            .chain(core::iter::once(
                Space::new(Length::Fill, Length::Units(15)).into(),
            ))
            .collect(),
    )
    .spacing(5)
    .width(Length::Fill)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    // The texts take the names as arguments, so they must come out whole in every
    // language, with the English fallback off.
    #[test]
    fn notices_are_complete_in_every_language() {
        for meta in i18n::list_localizations() {
            let lang = meta.language_identifier;
            let i18n = LocalizationHandle::load_expect(&lang).read();
            for key in ["origin-tagline", "origin-header"].iter().chain(&NOTICES) {
                let text = text(&i18n, key);
                assert_ne!(text, *key, "{lang} has no text for {key}");
                assert!(!text.contains('{'), "{lang}: {text}");
            }
            assert!(text(&i18n, "origin-tagline").contains(ORIGINAL_NAME));
            assert!(text(&i18n, "origin-modified").contains(MODIFIED_SINCE));
            assert!(text(&i18n, "origin-source").contains(SOURCE_URL));
            assert!(text(&i18n, "origin-accounts").contains(ACCOUNTS_URL));
        }
    }
}
