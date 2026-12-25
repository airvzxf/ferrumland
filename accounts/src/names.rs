//! Which names and passwords an account can have.

use crate::error::Error;
use censor::Censor;

/// Names that look official. They are compared without `-` and `_`.
const RESERVED: [&str; 11] = [
    "admin",
    "administrator",
    "moderator",
    "mod",
    "staff",
    "support",
    "system",
    "server",
    "root",
    "ferrumland",
    "veloren",
];

/// The most common passwords with 8 characters or more, in lower case. They are
/// the first ones that somebody who guesses tries.
const COMMON: [&str; 52] = [
    "0123456789",
    "123123123",
    "12341234",
    "12344321",
    "12345678",
    "123456789",
    "1234567890",
    "123456789a",
    "12345678a",
    "1234qwer",
    "123qweasd",
    "1q2w3e4r",
    "1q2w3e4r5t",
    "1qaz2wsx",
    "87654321",
    "987654321",
    "abc12345",
    "abcd1234",
    "admin123",
    "asdf1234",
    "asdfasdf",
    "asdfghjkl",
    "barcelona",
    "baseball",
    "butterfly",
    "computer",
    "contrasena",
    "contraseña",
    "football",
    "iloveyou",
    "internet",
    "jennifer",
    "liverpool",
    "michelle",
    "minecraft",
    "p@ssw0rd",
    "passw0rd",
    "password",
    "password1",
    "password12",
    "password123",
    "princess",
    "q1w2e3r4",
    "qwer1234",
    "qwerty12",
    "qwerty123",
    "qwertyuiop",
    "starwars",
    "sunshine",
    "superman",
    "trustno1",
    "whatever",
];

/// The rules that never change, so any account that exists follows them.
pub fn check_format(name: &str) -> Result<(), Error> {
    if !(3..=32).contains(&name.len()) {
        Err(Error::NameLength)
    } else if !name
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
    {
        Err(Error::NameCharacters)
    } else {
        Ok(())
    }
}

/// If a name looks official, so that only the owner can give it.
pub fn is_reserved(name: &str) -> bool {
    let letters = name.replace(['-', '_'], "").to_ascii_lowercase();
    RESERVED.contains(&letters.as_str())
}

/// The rules for a new name.
pub fn check_new(name: &str, banned: &Censor) -> Result<(), Error> {
    check_format(name)?;
    if is_reserved(name) || banned.check(name) {
        return Err(Error::NameRefused);
    }
    Ok(())
}

/// The rules for a new password of the account with this name.
pub fn check_new_password(name: &str, password: &str, again: &str) -> Result<(), Error> {
    let lower = password.to_lowercase();
    let first = lower.chars().next();
    if !(8..=128).contains(&password.chars().count()) {
        Err(Error::PasswordLength)
    } else if name.len() >= 4 && lower.contains(&name.to_lowercase()) {
        Err(Error::PasswordHasName)
    } else if lower.chars().all(|c| Some(c) == first) {
        Err(Error::PasswordRepeats)
    } else if COMMON.contains(&lower.as_str()) {
        Err(Error::PasswordCommon)
    } else if password != again {
        Err(Error::PasswordsDiffer)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(name: &str) -> Result<(), Error> {
        let banned = Censor::Custom(["badword".to_owned()].into());
        check_new(name, &banned)
    }

    #[test]
    fn length_and_characters() {
        assert_eq!(check("ab"), Err(Error::NameLength));
        assert_eq!(check("abc"), Ok(()));
        assert_eq!(check(&"a".repeat(32)), Ok(()));
        assert_eq!(check(&"a".repeat(33)), Err(Error::NameLength));
        assert_eq!(check("Some-Name_1"), Ok(()));
        for name in ["with space", "ñandú", "a.b.c", "<b>name", "name\n"] {
            assert_eq!(check(name), Err(Error::NameCharacters), "{name}");
        }
    }

    #[test]
    fn reserved() {
        for name in RESERVED {
            assert_eq!(check(name), Err(Error::NameRefused), "{name}");
        }
        for name in ["Admin", "_ad-min_", "M-O-D", "ferrum_land"] {
            assert_eq!(check(name), Err(Error::NameRefused), "{name}");
        }
        for name in ["modest", "admin2", "rooted"] {
            assert_eq!(check(name), Ok(()), "{name}");
        }
    }

    #[test]
    fn banned() {
        for name in ["badword", "BadWord", "my_b4d-word_1", "xbadwordx"] {
            assert_eq!(check(name), Err(Error::NameRefused), "{name}");
        }
    }

    #[test]
    fn passwords() {
        let check = |password: &str| check_new_password("somebody", password, password);
        assert_eq!(check("horse 1"), Err(Error::PasswordLength));
        assert_eq!(check("horse 12"), Ok(()));
        // Characters, not bytes.
        assert_eq!(check("ñandúes"), Err(Error::PasswordLength));
        assert_eq!(check(&"ñu".repeat(64)), Ok(()));
        assert_eq!(check(&"horse".repeat(26)), Err(Error::PasswordLength));
        assert_eq!(
            check_new_password("somebody", "horse 12", "horse 13"),
            Err(Error::PasswordsDiffer)
        );
    }

    #[test]
    fn weak_passwords() {
        let check = |name: &str, password: &str| check_new_password(name, password, password);
        for (name, password) in [
            ("Anna", "my name is aNNa"),
            ("anna", "ANNA1234"),
            ("some-body_1", "Some-Body_1"),
        ] {
            assert_eq!(check(name, password), Err(Error::PasswordHasName));
        }
        // A short name is part of many words.
        assert_eq!(check("Ann", "annoying horse"), Ok(()));
        assert_eq!(check("", "correct horse"), Ok(()));

        for password in ["aaaaaaaa", "        ", "ññññññññ", "AAAAaaaa"] {
            assert_eq!(check("somebody", password), Err(Error::PasswordRepeats));
        }
        assert_eq!(check("somebody", "aaaaaaab"), Ok(()));

        for password in COMMON.iter().chain(&["PassWord", "CONTRASEÑA"]) {
            assert_eq!(check("somebody", password), Err(Error::PasswordCommon));
        }
        assert_eq!(check("somebody", "password horse"), Ok(()));
    }
}
