//! The service without a network, with a clock that only moves when asked.
#![allow(dead_code)] // Each test file uses a part of it.

use axum::{
    Router,
    body::{Body, to_bytes},
    extract::ConnectInfo,
    http::{HeaderMap, Request, StatusCode, request::Builder},
};
use ferrumland_accounts::{
    limits::Limits,
    secret::net_prehash,
    service::Service,
    store::{Clock, Store},
    web,
};
use serde_json::{Value, json};
use std::{
    fs,
    net::SocketAddr,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, UNIX_EPOCH},
};
use tempfile::TempDir;
use tower::ServiceExt;

pub const PASSWORD: &str = "correct horse";
pub const DAY: u64 = 24 * 60 * 60;
/// The day when the tests start, at 00:00 UTC: 2026-12-24. Until the end of
/// 2027-01-07 there is time to cancel a deletion that is asked for then.
pub const START: u64 = 20_811 * DAY;
/// What the tests use when they do not look at the limits.
const NO_LIMITS: Limits = Limits {
    secrets: (usize::MAX, Duration::MAX),
    attempts: (usize::MAX, Duration::MAX),
    accounts: (usize::MAX, Duration::MAX),
    accounts_total: usize::MAX,
};

pub struct Site {
    app: Router,
    pub folder: TempDir,
    seconds: Arc<AtomicU64>,
}

pub struct Answer {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: String,
}

impl Answer {
    /// The recovery code in the page.
    pub fn code(&self) -> String {
        let (_, rest) = self.body.split_once("<code>").expect("there is a code");
        rest.split_once("</code>").unwrap().0.to_owned()
    }

    pub fn json(&self) -> Value { serde_json::from_str(&self.body).unwrap() }
}

/// The form to create an account.
pub fn new_account<'a>(name: &'a str, password: &'a str) -> [(&'a str, &'a str); 4] {
    [
        ("name", name),
        ("new_password", password),
        ("again", password),
        ("confirm", "yes"),
    ]
}

pub fn encode(fields: &[(&str, &str)]) -> String {
    let encode = |text: &str| -> String {
        text.bytes()
            .map(|byte| match byte {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => char::from(byte).to_string(),
                _ => format!("%{byte:02X}"),
            })
            .collect()
    };
    let pairs = fields
        .iter()
        .map(|(name, value)| format!("{}={}", encode(name), encode(value)));
    pairs.collect::<Vec<_>>().join("&")
}

fn clock_of_store(seconds: &Arc<AtomicU64>) -> Clock {
    let seconds = seconds.clone();
    Box::new(move || UNIX_EPOCH + Duration::from_secs(START + seconds.load(Ordering::SeqCst)))
}

impl Site {
    pub fn new() -> Self { Self::with(NO_LIMITS, &[]) }

    pub fn with(limits: Limits, banned: &[&str]) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let seconds = Arc::new(AtomicU64::new(0));
        let store = Store::create(folder.path(), clock_of_store(&seconds)).unwrap();
        let banned = banned.iter().map(|word| (*word).to_owned()).collect();
        let start = Instant::now();
        let clock = {
            let seconds = seconds.clone();
            Box::new(move || start + Duration::from_secs(seconds.load(Ordering::SeqCst)))
        };
        let service = Service::new(store, banned, limits, clock);
        Self {
            app: web::router(Arc::new(service)),
            folder,
            seconds,
        }
    }

    pub fn wait(&self, seconds: u64) { self.seconds.fetch_add(seconds, Ordering::SeqCst); }

    /// The database of the service, as a command opens it, with the same clock.
    pub fn store(&self) -> Store {
        Store::open(self.folder.path(), clock_of_store(&self.seconds)).unwrap()
    }

    /// Sends a request from this address.
    pub async fn send_from(&self, peer: &str, request: Builder, body: String) -> Answer {
        let peer = SocketAddr::new(peer.parse().unwrap(), 1234);
        let request: Request<Body> = request
            .extension(ConnectInfo(peer))
            .body(body.into())
            .unwrap();
        let (parts, body) = self
            .app
            .clone()
            .oneshot(request)
            .await
            .unwrap()
            .into_parts();
        let body = to_bytes(body, usize::MAX).await.unwrap();
        Answer {
            status: parts.status,
            headers: parts.headers,
            body: String::from_utf8(body.into()).unwrap(),
        }
    }

    pub async fn send(&self, request: Builder, body: String) -> Answer {
        self.send_from("198.51.100.1", request, body).await
    }

    pub async fn get(&self, path: &str) -> Answer {
        self.send(Request::get(path), String::new()).await
    }

    /// Sends a form from this address.
    pub async fn form_from(&self, peer: &str, path: &str, fields: &[(&str, &str)]) -> Answer {
        let request =
            Request::post(path).header("content-type", "application/x-www-form-urlencoded");
        self.send_from(peer, request, encode(fields)).await
    }

    pub async fn form(&self, path: &str, fields: &[(&str, &str)]) -> Answer {
        self.form_from("198.51.100.1", path, fields).await
    }

    /// Calls the service as the game does, without a `Content-Type`.
    pub async fn call(&self, path: &str, body: Value) -> Answer {
        self.send(Request::post(path), body.to_string()).await
    }

    /// Creates an account with [`PASSWORD`] from this address.
    pub async fn create_from(&self, peer: &str, name: &str) -> Answer {
        self.form_from(peer, "/create", &new_account(name, PASSWORD))
            .await
    }

    /// Uses a recovery code to choose a password.
    pub async fn recover(&self, name: &str, code: &str, password: &str) -> Answer {
        let fields = [
            ("name", name),
            ("code", code),
            ("new_password", password),
            ("again", password),
        ];
        self.form("/recover", &fields).await
    }

    /// Asks for the deletion of an account.
    pub async fn delete(&self, name: &str, secret: &str) -> Answer {
        let fields = [("name", name), ("password", secret), ("confirm", "yes")];
        self.form("/delete", &fields).await
    }

    /// Cancels the deletion of an account.
    pub async fn keep(&self, name: &str, secret: &str, password: &str) -> Answer {
        let fields = [
            ("name", name),
            ("password", secret),
            ("new_password", password),
            ("again", password),
        ];
        self.form("/keep", &fields).await
    }

    /// Creates an account with [`PASSWORD`], and gives its recovery code.
    pub async fn create(&self, name: &str) -> String {
        let answer = self.create_from("198.51.100.1", name).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        answer.code()
    }

    pub async fn sign_in(&self, name: &str, password: &str) -> Answer {
        let body = json!({ "username": name, "password": net_prehash(password) });
        self.call("/generate_token", body).await
    }

    /// Signs in with the right password, and gives the token.
    pub async fn token(&self, name: &str, password: &str) -> Value {
        let answer = self.sign_in(name, password).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        answer.json()["token"].clone()
    }

    pub async fn verify(&self, token: &Value) -> Answer {
        self.call("/verify", json!({ "token": token })).await
    }

    /// Looks for these texts in all the files of the database.
    pub fn assert_not_in_files(&self, texts: &[&str]) {
        for file in fs::read_dir(self.folder.path()).unwrap() {
            let path = file.unwrap().path();
            let bytes = fs::read(&path).unwrap();
            for text in texts {
                let mut parts = bytes.windows(text.len());
                let found = parts.any(|part| part == text.as_bytes());
                assert!(!found, "{text} is still in {path:?}");
            }
        }
    }
}
