//! Passwords and recovery codes: how they are hashed and how codes are made.

use argon2::{Config, Variant};

/// The digits of Crockford's base32: there is no I, L, O or U.
const DIGITS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// 20 digits of 5 bits: 100 bits, too many to guess.
const CODE_LENGTH: usize = 20;

/// What the game sends instead of the password. It has to give the same as the
/// private function of `authc` with this name: see `tests/game.rs`.
///
/// It is argon2 too, with 4 MiB: as the functions below, call it only from
/// `Service::work`.
pub fn net_prehash(password: &str) -> String {
    let salt = fxhash::hash64(password);
    let config = Config {
        variant: Variant::Argon2i,
        time_cost: 3,
        mem_cost: 4096,
        ..Default::default()
    };
    let bytes = argon2::hash_raw(password.as_bytes(), &salt.to_le_bytes(), &config)
        .expect("the parameters are constant and right");
    hex::encode(bytes)
}

/// The hash that goes to the database. It takes about 20 MiB and some
/// milliseconds, the same as [`matches`]: call both only from `Service::work`.
pub fn hash(secret: &str) -> String {
    let config = Config {
        variant: Variant::Argon2id,
        mem_cost: 19456,
        time_cost: 2,
        lanes: 1,
        ..Default::default()
    };
    let salt: [u8; 16] = rand::random();
    argon2::hash_encoded(secret.as_bytes(), &salt, &config)
        .expect("the parameters are constant and right")
}

#[cfg(test)]
thread_local! {
    /// How many times this thread called [`matches`], which is what takes time.
    pub static CHECKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub fn matches(hash: &str, secret: &str) -> bool {
    #[cfg(test)]
    CHECKS.set(CHECKS.get() + 1);
    argon2::verify_encoded(hash, secret.as_bytes()).unwrap_or(false)
}

/// A new recovery code, as the player sees it: `XXXXX-XXXXX-XXXXX-XXXXX`.
pub fn new_code() -> String {
    let random: [u8; CODE_LENGTH] = rand::random();
    let digits = random.map(|byte| char::from(DIGITS[usize::from(byte % 32)]));
    let groups: Vec<String> = digits.chunks(5).map(String::from_iter).collect();
    groups.join("-")
}

/// The code without what may change when somebody copies it by hand.
pub fn normalize_code(code: &str) -> String {
    code.chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        })
        .collect()
}

/// If a text that [`normalize_code`] gave can be a code.
pub fn is_code(text: &str) -> bool {
    text.len() == CODE_LENGTH && text.bytes().all(|digit| DIGITS.contains(&digit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_are_salted_and_have_the_parameters() {
        let hash = hash("secret");
        assert!(
            hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
            "{hash}"
        );
        assert_ne!(hash, super::hash("secret"));
        assert!(matches(&hash, "secret"));
        assert!(!matches(&hash, "Secret"));
        assert!(!matches("not a hash", "secret"));
    }

    #[test]
    fn codes_have_the_format() {
        let code = new_code();
        assert_ne!(code, new_code());
        let groups: Vec<&str> = code.split('-').collect();
        assert_eq!(groups.len(), 4);
        for group in groups {
            assert_eq!(group.len(), 5);
            assert!(group.bytes().all(|digit| DIGITS.contains(&digit)));
        }
        assert_eq!(normalize_code(&code), code.replace('-', ""));
        assert!(is_code(&normalize_code(&code)));
    }

    #[test]
    fn what_cannot_be_a_code() {
        assert!(is_code("0123456789ABCDEFGHJK"));
        for text in [
            "",
            "0123456789ABCDEFGHJ",
            "0123456789ABCDEFGHJKM",
            // There is no U.
            "0123456789ABCDEFGHJU",
            "0123456789abcdefghjk",
            // 20 bytes, but not 20 digits.
            "ññññññññññ",
        ] {
            assert!(!is_code(text), "{text}");
        }
    }

    #[test]
    fn codes_are_read_as_people_write_them() {
        assert_eq!(normalize_code(" o0iIl-1abc\tz- "), "001111ABCZ");
    }
}
