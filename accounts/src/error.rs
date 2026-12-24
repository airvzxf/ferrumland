//! Everything that can go wrong with a request.

use axum::http::StatusCode;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NameLength,
    NameCharacters,
    /// The name looks official or offensive.
    NameRefused,
    NameTaken,
    PasswordLength,
    PasswordHasName,
    /// It is only one character, repeated.
    PasswordRepeats,
    PasswordCommon,
    PasswordsDiffer,
    /// The box of the form is not checked.
    NotConfirmed,
    WrongPassword,
    WrongCode,
    UnknownUser,
    InvalidToken,
    TooManyCalls,
    TooManyAccounts,
    /// Too many requests wait for a hash.
    Busy,
    /// The log has the details.
    Internal,
}

impl Error {
    pub fn status(self) -> StatusCode {
        match self {
            Self::TooManyCalls | Self::TooManyAccounts => StatusCode::TOO_MANY_REQUESTS,
            Self::Busy => StatusCode::SERVICE_UNAVAILABLE,
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
            _ => StatusCode::BAD_REQUEST,
        }
    }
}

/// For the game and the command line; the page has its own texts. Those that
/// the auth server of Veloren has too are the same here.
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NameLength => {
                "The request was invalid in some form. Reason: Username must be between 3 and 32 \
                 characters inclusive."
            },
            Self::NameCharacters => {
                "The request was invalid in some form. Reason: Illegal character in username."
            },
            Self::NameRefused => "That username is not allowed.",
            Self::NameTaken => "That username is already taken.",
            Self::PasswordLength => "The password must have between 8 and 128 characters.",
            Self::PasswordHasName => "The password contains the username.",
            Self::PasswordRepeats => "The password is only one character, repeated.",
            Self::PasswordCommon => "The password is one of the most common ones.",
            Self::PasswordsDiffer => "The passwords are not the same.",
            Self::NotConfirmed => "The box is not checked.",
            Self::WrongPassword => {
                "The username + password combination was incorrect or the user does not exist."
            },
            Self::WrongCode => "The username or the recovery code is wrong.",
            Self::UnknownUser => "That user does not exist.",
            Self::InvalidToken => "The given token is invalid.",
            Self::TooManyCalls | Self::TooManyAccounts => {
                "You are sending too many requests. Please slow down."
            },
            Self::Busy => "The service is busy. Please try again in a moment.",
            Self::Internal => "Internal error.",
        })
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        // SQLite names tables and columns in its errors, never their values.
        tracing::error!(%error, "the database failed");
        Self::Internal
    }
}
