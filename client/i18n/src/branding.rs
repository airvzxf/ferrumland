//! Puts this game's name in the texts that come from Veloren.
//!
//! The change is made while loading instead of in the files, so the
//! translations stay equal to Veloren's and new ones need no work.
//!
//! A text that really speaks about Veloren takes the name as an argument, as
//! `ferrumland/origin.ftl` does.

use common_base::branding::{ACCOUNTS_URL, GAME_NAME, ORIGINAL_NAME};

/// The name as the translations write it. The first match wins, so a longer
/// text goes before the shorter one it contains.
const RENAMES: [(&str, &str); 6] = [
    // The page to create an account, which is not the one of Veloren.
    ("https://veloren.net/account", ACCOUNTS_URL),
    (ORIGINAL_NAME, GAME_NAME),
    ("Велорен", "Феррумленд"),
    // The Korean particle changes after a vowel.
    ("벨로렌은", "페럼랜드는"),
    ("벨로렌", "페럼랜드"),
    ("เวโลเรน", "เฟอร์รัมแลนด์"),
];

/// A loading tip invites the player to Veloren's Discord server, which is not
/// a place to ask about this game.
fn is_chat_invitation(line: &str) -> bool {
    let is_tip = line
        .trim_start()
        .strip_prefix(".a")
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));

    is_tip && (line.contains("Discord") || line.contains("디스코드"))
}

pub(crate) fn rename(src: &str) -> String {
    // The line stays, empty, so that errors still point to the right one.
    let src = src
        .split('\n')
        .map(|line| if is_chat_invitation(line) { "" } else { line })
        .collect::<Vec<_>>()
        .join("\n");

    RENAMES
        .iter()
        .fold(src, |src, (old, new)| src.replace(old, new))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LocalizationHandle, REFERENCE_LANG, assets, list_localizations};
    use std::{fs, path::Path};

    fn for_each_ftl(dir: &Path, check: &mut impl FnMut(&Path, &str)) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                for_each_ftl(&path, check);
            } else if path.extension().is_some_and(|ext| ext == "ftl") {
                check(&path, &fs::read_to_string(&path).unwrap());
            }
        }
    }

    #[test]
    fn no_language_keeps_the_old_name() {
        let root = assets::find_root().unwrap().join("assets/voxygen/i18n");
        let mut files = 0;
        for_each_ftl(&root, &mut |path, src| {
            files += 1;
            let renamed = rename(src);
            for (old, _) in RENAMES {
                assert!(!renamed.contains(old), "{old} is still in {path:?}");
            }
            assert!(!renamed.contains("veloren.net"), "a link in {path:?}");
            assert_eq!(src.split('\n').count(), renamed.split('\n').count());
        });
        assert!(files > 0);
    }

    #[test]
    fn keys_and_links_do_not_change() {
        let src = "veloren-core-sword = Sword\nlink = https://veloren.net/blog/";
        assert_eq!(rename(src), src);
    }

    #[test]
    fn account_link_goes_to_our_page() {
        assert_eq!(
            rename("link = https://veloren.net/account/."),
            format!("link = {ACCOUNTS_URL}/.")
        );
    }

    // Fails if a sync with Veloren changes the link in the texts.
    #[test]
    fn login_text_has_our_accounts_page() {
        let i18n = LocalizationHandle::load_expect(REFERENCE_LANG).read();
        assert!(i18n.get_msg("main-login_process").contains(ACCOUNTS_URL));
    }

    #[test]
    fn korean_particle_follows_the_name() {
        assert_eq!(rename("벨로렌은 벨로렌의"), "페럼랜드는 페럼랜드의");
    }

    // Fails if a sync with Veloren drops the call to `rename`.
    #[test]
    fn loaded_texts_have_the_new_name() {
        let i18n = LocalizationHandle::load_expect(REFERENCE_LANG).read();
        assert!(i18n.get_msg("main-notice").contains(GAME_NAME));
        assert!(!i18n.get_msg("main-notice").contains(ORIGINAL_NAME));
    }

    #[test]
    fn no_loading_tip_invites_to_veloren_chat() {
        for meta in list_localizations() {
            let lang = meta.language_identifier;
            let i18n = LocalizationHandle::load_expect(&lang).read();
            // More seeds than tips, to go through all of them.
            for seed in 0..64 {
                if let Some(tip) = i18n.try_variation("loading-tips", seed) {
                    assert!(
                        !tip.contains("Discord") && !tip.contains("디스코드"),
                        "{lang}: {tip}"
                    );
                }
            }
        }
    }
}
