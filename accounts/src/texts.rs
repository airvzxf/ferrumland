//! All that the page says, in each language.

use crate::{dates::Day, error::Error};
use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use std::convert::Infallible;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
        }
    }

    pub fn texts(self) -> &'static Texts {
        match self {
            Self::En => &EN,
            Self::Es => &ES,
        }
    }

    pub fn other(self) -> Self {
        match self {
            Self::En => Self::Es,
            Self::Es => Self::En,
        }
    }

    fn from_code(code: &str) -> Option<Self> {
        [Self::En, Self::Es]
            .into_iter()
            .find(|lang| lang.code().eq_ignore_ascii_case(code))
    }

    /// The language that somebody chose with a link, as in `?lang=es`.
    fn from_query(query: &str) -> Option<Self> {
        query
            .split('&')
            .find_map(|part| Self::from_code(part.strip_prefix("lang=")?))
    }

    /// The one that the browser likes most, as in `es-MX,es;q=0.9,en;q=0.8`.
    fn from_accept_language(header: &str) -> Option<Self> {
        let mut best = (0.0, None);
        for item in header.split(',') {
            let (tag, weight) = item.split_once(';').unwrap_or((item, "q=1"));
            let language = tag.split('-').next().unwrap_or(tag).trim();
            let weight = weight.trim().strip_prefix("q=");
            let weight: f32 = weight.and_then(|q| q.parse().ok()).unwrap_or(0.0);
            if weight > best.0
                && let Some(lang) = Self::from_code(language)
            {
                best = (weight, Some(lang));
            }
        }
        best.1
    }
}

impl<S: Sync> FromRequestParts<S> for Lang {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        let chosen = parts.uri.query().and_then(Self::from_query);
        let header = parts.headers.get(header::ACCEPT_LANGUAGE);
        let header = header.and_then(|value| value.to_str().ok());
        Ok(chosen
            .or_else(|| Self::from_accept_language(header?))
            .unwrap_or(Self::En))
    }
}

/// The texts of a form, or of the page after it.
pub struct Section {
    pub title: &'static str,
    pub about: &'static str,
    /// The button of the form.
    pub button: &'static str,
    pub done_title: &'static str,
    pub done: &'static str,
}

/// They are HTML. `{rules}`, `{privacy}` and `{keep}` are the addresses of
/// those pages, and `{date}` is the last day to cancel a deletion.
pub struct Texts {
    /// The name of the language.
    pub language: &'static str,
    /// How a date is written, with `{day}`, `{month}` and `{year}`.
    pub date: &'static str,
    pub months: [&'static str; 12],

    pub create: Section,
    pub password: Section,
    pub recover: Section,
    pub delete: Section,
    pub keep: Section,
    pub more: &'static str,
    pub back: &'static str,

    pub name: &'static str,
    pub name_hint: &'static str,
    pub current_password: &'static str,
    pub password_or_code: &'static str,
    pub first_password: &'static str,
    pub new_password: &'static str,
    pub password_hint: &'static str,
    pub again: &'static str,
    pub code: &'static str,
    pub accept: &'static str,
    pub confirm: &'static str,

    pub new_code: &'static str,
    pub new_code_about: &'static str,

    pub rules_title: &'static str,
    pub rules: &'static str,
    pub privacy_title: &'static str,
    pub privacy: &'static str,
    pub source: &'static str,
    pub credit: &'static str,

    pub not_found_title: &'static str,
    pub not_found: &'static str,
    pub refused_title: &'static str,
    pub refused: &'static str,

    pub name_length: &'static str,
    pub name_characters: &'static str,
    pub name_refused: &'static str,
    pub name_taken: &'static str,
    pub password_length: &'static str,
    pub password_has_name: &'static str,
    pub password_repeats: &'static str,
    pub password_common: &'static str,
    pub passwords_differ: &'static str,
    pub password_same: &'static str,
    pub not_confirmed: &'static str,
    pub wrong_password: &'static str,
    pub wrong_code: &'static str,
    pub wrong_secret: &'static str,
    pub waits: &'static str,
    pub nothing_to_cancel: &'static str,
    pub too_many_calls: &'static str,
    pub too_many_accounts: &'static str,
    pub busy: &'static str,
    pub internal: &'static str,
}

impl Texts {
    /// As people write it: "January 7, 2027".
    pub fn date(&self, day: Day) -> String {
        let (year, month, day) = day.date();
        self.date
            .replace("{day}", &day.to_string())
            .replace("{month}", self.months[month - 1])
            .replace("{year}", &year.to_string())
    }

    pub fn error(&self, error: Error) -> &'static str {
        match error {
            Error::NameLength => self.name_length,
            Error::NameCharacters => self.name_characters,
            Error::NameRefused => self.name_refused,
            Error::NameTaken => self.name_taken,
            Error::PasswordLength => self.password_length,
            Error::PasswordHasName => self.password_has_name,
            Error::PasswordRepeats => self.password_repeats,
            Error::PasswordCommon => self.password_common,
            Error::PasswordsDiffer => self.passwords_differ,
            Error::PasswordSame => self.password_same,
            Error::NotConfirmed => self.not_confirmed,
            Error::WrongPassword => self.wrong_password,
            Error::WrongCode => self.wrong_code,
            Error::WrongSecret => self.wrong_secret,
            Error::Waits(_) => self.waits,
            Error::NothingToCancel => self.nothing_to_cancel,
            Error::TooManyCalls => self.too_many_calls,
            Error::TooManyAccounts => self.too_many_accounts,
            Error::Busy => self.busy,
            // The page never has the first two.
            Error::UnknownUser | Error::InvalidToken | Error::Internal => self.internal,
        }
    }
}

static EN: Texts = Texts {
    language: "English",
    date: "{month} {day}, {year}",
    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],

    create: Section {
        title: "Create your Ferrumland account",
        about: "With this account you enter the servers of Ferrumland. It keeps your name for \
                you, and your characters are tied to it.",
        button: "Create the account",
        done_title: "Your account is ready",
        done: "Open the game and enter with your name and your password.",
    },
    password: Section {
        title: "Change your password",
        about: "You need the password that you have now. If you forgot it, use your recovery code.",
        button: "Change the password",
        done_title: "Your password has changed",
        done: "Use the new one the next time that you enter the game. If the game is open with \
               this account, it stays connected until you leave.",
    },
    recover: Section {
        title: "Recover your account",
        about: "If you forgot your password, choose a new one with the recovery code that you got \
                when you created the account.",
        button: "Recover the account",
        done_title: "Your account is yours again",
        done: "Your password has changed: use the new one to enter the game. The recovery code \
               that you used does not work any more. If the game is open with this account, it \
               stays connected until you leave.",
    },
    delete: Section {
        title: "Delete your account",
        about: "You need your password or your recovery code. The account closes at once, and \
                after 14 days it is deleted for ever, with its characters. Until then you can \
                change your mind.",
        button: "Delete the account",
        done_title: "Your account will be deleted",
        done: "Until {date} (UTC) you can <a href=\"{keep}\">cancel it here</a> with your \
               password or your recovery code. After that day, the account and its characters are \
               deleted for ever. Meanwhile nobody can enter the game with it. If the game is open \
               with this account, it stays connected until you leave or the server restarts.",
    },
    keep: Section {
        title: "Cancel the deletion of your account",
        about: "If your account is waiting to be deleted, you can keep it. You need your password \
                or your recovery code, and you have to choose a new password, in case somebody \
                else knew the old one. If you have your recovery code, use it: you will get a new \
                one, and the old one will stop working, in case somebody else knew it too.",
        button: "Keep the account",
        done_title: "You keep your account",
        done: "It will not be deleted. Use the new password to enter the game. If it was not you \
               who asked to delete it, somebody knew your password or your recovery code: change \
               the password wherever you use the same one.",
    },
    more: "If you already have an account",
    back: "Go to the first page",

    name: "User name",
    name_hint: "From 3 to 32 characters: letters without accents, digits, - and _. Other players \
                see it.",
    current_password: "Current password",
    password_or_code: "Password or recovery code",
    first_password: "Password",
    new_password: "New password",
    password_hint: "From 8 to 128 characters. It cannot contain your user name, nor be a very \
                    common one.",
    again: "The same password again",
    code: "Recovery code",
    accept: "I am 13 or older, and I have read <a href=\"{rules}\" target=\"_blank\">the \
             rules</a> and <a href=\"{privacy}\" target=\"_blank\">the privacy notice</a>",
    confirm: "I want to delete my account and its characters for ever",

    new_code: "Your recovery code",
    new_code_about: "Write it down now and keep it in a safe place: this is the only time that \
                     you will see it. If you forget your password, you need it to choose a new \
                     one. Without it, nobody can give you the account back.",

    rules_title: "Rules",
    rules: include_str!("../texts/rules.en.html"),
    privacy_title: "Privacy notice",
    privacy: include_str!("../texts/privacy.en.html"),
    source: "Source code",
    credit: "Based on <a href=\"https://veloren.net\">Veloren</a>, created by its community",

    not_found_title: "This page does not exist",
    not_found: "The address may be wrong.",
    refused_title: "This form came from another site",
    refused: "For your safety, only the forms of this site work here.",

    name_length: "The name must have from 3 to 32 characters.",
    name_characters: "The name can only have letters without accents, digits, - and _.",
    name_refused: "That name is not allowed. Choose another one.",
    name_taken: "Somebody already has that name. Choose another one.",
    password_length: "The password must have from 8 to 128 characters.",
    password_has_name: "The password cannot contain your user name: everybody sees it, so it is \
                        the first thing that others try.",
    password_repeats: "The password cannot be the same character all the time: it is very easy to \
                       guess.",
    password_common: "That password is one of the most common ones, the first that others try. \
                      Choose another one.",
    passwords_differ: "The two passwords are not the same. Write them again.",
    password_same: "The new password has to be different from the one of now.",
    not_confirmed: "You have to check the box to go on.",
    wrong_password: "The name or the password is wrong.",
    wrong_code: "The name or the recovery code is wrong.",
    wrong_secret: "The name, the password or the recovery code is wrong.",
    waits: "This account is waiting to be deleted. Until {date} (UTC) you can <a \
            href=\"{keep}\">cancel it here</a>.",
    nothing_to_cancel: "This account is not waiting to be deleted: there is nothing to cancel.",
    too_many_calls: "Too many attempts. Wait 15 minutes and try again.",
    too_many_accounts: "Too many new accounts today. Try again tomorrow.",
    busy: "The service is busy. Try again in a moment.",
    internal: "Something failed here, and it is not your fault. Try again later.",
};

static ES: Texts = Texts {
    language: "Español",
    date: "{day} de {month} de {year}",
    months: [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],

    create: Section {
        title: "Crea tu cuenta de Ferrumland",
        about: "Con esta cuenta entras en los servidores de Ferrumland. Guarda tu nombre para ti, \
                y tus personajes van unidos a ella.",
        button: "Crear la cuenta",
        done_title: "Tu cuenta está lista",
        done: "Abre el juego y entra con tu nombre y tu contraseña.",
    },
    password: Section {
        title: "Cambia tu contraseña",
        about: "Necesitas la contraseña que tienes ahora. Si la olvidaste, usa tu código de \
                recuperación.",
        button: "Cambiar la contraseña",
        done_title: "Tu contraseña ha cambiado",
        done: "Usa la nueva la próxima vez que entres en el juego. Si el juego está abierto con \
               esta cuenta, sigue conectado hasta que salgas.",
    },
    recover: Section {
        title: "Recupera tu cuenta",
        about: "Si olvidaste tu contraseña, elige una nueva con el código de recuperación que \
                recibiste al crear la cuenta.",
        button: "Recuperar la cuenta",
        done_title: "Tu cuenta vuelve a ser tuya",
        done: "Tu contraseña ha cambiado: usa la nueva para entrar en el juego. El código de \
               recuperación que usaste ya no sirve. Si el juego está abierto con esta cuenta, \
               sigue conectado hasta que salgas.",
    },
    delete: Section {
        title: "Borra tu cuenta",
        about: "Necesitas tu contraseña o tu código de recuperación. La cuenta se cierra al \
                momento y, después de 14 días, se borra para siempre con sus personajes. Hasta \
                entonces puedes arrepentirte.",
        button: "Borrar la cuenta",
        done_title: "Tu cuenta se va a borrar",
        done: "Hasta el {date} (hora UTC) puedes <a href=\"{keep}\">cancelarlo aquí</a> con tu \
               contraseña o tu código de recuperación. Después de ese día, la cuenta y sus \
               personajes se borran para siempre. Mientras tanto, nadie puede entrar en el juego \
               con ella. Si el juego está abierto con esta cuenta, sigue conectado hasta que \
               salgas o se reinicie el servidor.",
    },
    keep: Section {
        title: "Cancela el borrado de tu cuenta",
        about: "Si tu cuenta está esperando a que la borremos, puedes conservarla. Necesitas tu \
                contraseña o tu código de recuperación, y tienes que elegir una contraseña nueva, \
                por si otra persona sabía la anterior. Si tienes tu código de recuperación, \
                úsalo: recibirás uno nuevo y el anterior dejará de servir, por si otra persona \
                también lo sabía.",
        button: "Conservar la cuenta",
        done_title: "Conservas tu cuenta",
        done: "No se va a borrar. Usa la contraseña nueva para entrar en el juego. Si no fuiste \
               tú quien pidió borrarla, alguien sabía tu contraseña o tu código de recuperación: \
               cambia la contraseña en todos los sitios donde uses la misma.",
    },
    more: "Si ya tienes una cuenta",
    back: "Ir a la primera página",

    name: "Nombre de usuario",
    name_hint: "De 3 a 32 caracteres: letras sin acentos ni eñes, números, - y _. Los demás \
                jugadores lo ven.",
    current_password: "Contraseña actual",
    password_or_code: "Contraseña o código de recuperación",
    first_password: "Contraseña",
    new_password: "Contraseña nueva",
    password_hint: "De 8 a 128 caracteres. No puede contener tu nombre de usuario ni ser una de \
                    las más comunes.",
    again: "La misma contraseña otra vez",
    code: "Código de recuperación",
    accept: "Tengo 13 años o más, y he leído <a href=\"{rules}\" target=\"_blank\">las reglas</a> \
             y <a href=\"{privacy}\" target=\"_blank\">el aviso de privacidad</a>",
    confirm: "Quiero borrar mi cuenta y sus personajes para siempre",

    new_code: "Tu código de recuperación",
    new_code_about: "Apúntalo ahora y guárdalo en un lugar seguro: es la única vez que lo verás. \
                     Si olvidas tu contraseña, lo necesitas para elegir otra. Sin él, nadie puede \
                     devolverte la cuenta.",

    rules_title: "Reglas",
    rules: include_str!("../texts/rules.es.html"),
    privacy_title: "Aviso de privacidad",
    privacy: include_str!("../texts/privacy.es.html"),
    source: "Código fuente",
    credit: "Basado en <a href=\"https://veloren.net\">Veloren</a>, creado por su comunidad",

    not_found_title: "Esta página no existe",
    not_found: "Puede que la dirección esté mal.",
    refused_title: "Este formulario vino de otro sitio",
    refused: "Por tu seguridad, aquí solo funcionan los formularios de este sitio.",

    name_length: "El nombre debe tener de 3 a 32 caracteres.",
    name_characters: "El nombre solo puede tener letras sin acentos ni eñes, números, - y _.",
    name_refused: "Ese nombre no está permitido. Elige otro.",
    name_taken: "Alguien ya tiene ese nombre. Elige otro.",
    password_length: "La contraseña debe tener de 8 a 128 caracteres.",
    password_has_name: "La contraseña no puede contener tu nombre de usuario: todos lo ven, así \
                        que es lo primero que otros prueban.",
    password_repeats: "La contraseña no puede ser siempre el mismo carácter: es muy fácil de \
                       adivinar.",
    password_common: "Esa contraseña es una de las más comunes, las primeras que otros prueban. \
                      Elige otra.",
    passwords_differ: "Las dos contraseñas no son iguales. Escríbelas otra vez.",
    password_same: "La contraseña nueva tiene que ser distinta de la actual.",
    not_confirmed: "Tienes que marcar la casilla para seguir.",
    wrong_password: "El nombre o la contraseña no son correctos.",
    wrong_code: "El nombre o el código de recuperación no son correctos.",
    wrong_secret: "El nombre, la contraseña o el código de recuperación no son correctos.",
    waits: "Esta cuenta está esperando a que la borremos. Hasta el {date} (hora UTC) puedes <a \
            href=\"{keep}\">cancelarlo aquí</a>.",
    nothing_to_cancel: "Esta cuenta no está esperando a que la borremos: no hay nada que cancelar.",
    too_many_calls: "Demasiados intentos. Espera 15 minutos y prueba otra vez.",
    too_many_accounts: "Demasiadas cuentas nuevas hoy. Prueba otra vez mañana.",
    busy: "El servicio está ocupado. Prueba otra vez en un momento.",
    internal: "Algo ha fallado aquí, y no es culpa tuya. Prueba otra vez más tarde.",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        for (day, english, spanish) in [
            (20_818, "December 31, 2026", "31 de diciembre de 2026"),
            (20_819, "January 1, 2027", "1 de enero de 2027"),
            (20_825, "January 7, 2027", "7 de enero de 2027"),
        ] {
            assert_eq!(EN.date(Day(day)), english);
            assert_eq!(ES.date(Day(day)), spanish);
        }
    }

    #[test]
    fn accept_language() {
        let lang = Lang::from_accept_language;
        assert_eq!(lang("es"), Some(Lang::Es));
        assert_eq!(lang("es-MX,es;q=0.9,en;q=0.8"), Some(Lang::Es));
        assert_eq!(lang("en-US, en;q=0.9, es;q=0.8"), Some(Lang::En));
        assert_eq!(lang("en;q=0.2, ES-es; q=0.7"), Some(Lang::Es));
        assert_eq!(lang("de, fr;q=0.9, es;q=0.1"), Some(Lang::Es));
        assert_eq!(lang("es;q=0, en;q=0.1"), Some(Lang::En));
        for other in ["", "de", "*", "est", "es;q=x", "es;q=NaN", ";;,,-"] {
            assert_eq!(lang(other), None, "{other}");
        }
    }

    #[test]
    fn query() {
        assert_eq!(Lang::from_query("lang=es"), Some(Lang::Es));
        assert_eq!(Lang::from_query("a=b&lang=en"), Some(Lang::En));
        for other in ["", "lang", "lang=", "lang=de", "xlang=es"] {
            assert_eq!(Lang::from_query(other), None, "{other}");
        }
    }
}
