//! How many times each address can do something.

mod common;

use axum::http::{Request, StatusCode};
use common::{PASSWORD, Site, new_account};
use ferrumland_accounts::limits::Limits;
use serde_json::json;

const MINUTE: u64 = 60;
const DAY: u64 = 24 * 60 * MINUTE;

fn site() -> Site { Site::with(Limits::default(), &[]) }

#[tokio::test]
async fn calls_that_check_a_secret() {
    let site = site();
    site.create("somebody").await;
    let game = json!({ "username": "somebody", "password": "wrong" });
    let form = [
        ("name", "somebody"),
        ("password", "wrong one"),
        ("code", "wrong"),
        ("new_password", PASSWORD),
        ("again", PASSWORD),
        ("confirm", "yes"),
    ];

    // 15 together, not 15 of each.
    for _ in 0..12 {
        let answer = site.call("/generate_token", game.clone()).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    }
    for path in ["/password", "/recover", "/delete"] {
        let answer = site.form(path, &form).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{path}");
    }

    for path in ["/password", "/recover", "/delete"] {
        let answer = site.form(path, &form).await;
        assert_eq!(answer.status, StatusCode::TOO_MANY_REQUESTS, "{path}");
        assert!(answer.body.contains("Too many attempts."), "{path}");
        assert!(answer.body.contains("value=\"somebody\""), "{path}");
    }
    let answer = site.call("/generate_token", game).await;
    assert_eq!(answer.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        answer.body,
        "You are sending too many requests. Please slow down."
    );

    // Not even with the right password, until the time passes.
    site.wait(15 * MINUTE - 1);
    let answer = site.sign_in("somebody", PASSWORD).await;
    assert_eq!(answer.status, StatusCode::TOO_MANY_REQUESTS);
    site.wait(1);
    site.token("somebody", PASSWORD).await;
}

#[tokio::test]
async fn an_address_does_not_use_up_the_calls_of_another() {
    let site = site();
    for _ in 0..16 {
        site.form_from("198.51.100.7", "/delete", &[]).await;
    }
    let limited = async |peer: &str, real_ip: Option<&str>| {
        let mut request =
            Request::post("/delete").header("content-type", "application/x-www-form-urlencoded");
        if let Some(address) = real_ip {
            request = request.header("X-Real-IP", address);
        }
        let answer = site.send_from(peer, request, String::new()).await;
        answer.status == StatusCode::TOO_MANY_REQUESTS
    };
    assert!(limited("198.51.100.7", None).await);
    assert!(limited("::ffff:198.51.100.7", None).await);
    assert!(!limited("198.51.100.8", None).await);
    // Only the proxy, on this machine, can say who calls.
    assert!(limited("198.51.100.7", Some("203.0.113.1")).await);
    assert!(limited("127.0.0.1", Some("198.51.100.7")).await);
    assert!(!limited("127.0.0.1", Some("203.0.113.1")).await);

    // This machine is not free of the limit.
    for _ in 0..15 {
        assert!(!limited("127.0.0.1", None).await);
    }
    assert!(limited("127.0.0.1", None).await);
    assert!(limited("::1", None).await);

    for n in 0..15 {
        assert!(!limited(&format!("2001:db8:1:2::{n}"), None).await);
    }
    assert!(limited("2001:db8:1:2:ffff::1", None).await);
    assert!(!limited("2001:db8:1:3::1", None).await);
}

#[tokio::test]
async fn a_48_counts_as_four_of_its_64() {
    let site = site();
    let status = async |peer: String| site.form_from(&peer, "/delete", &[]).await.status;
    for n in 0..60 {
        let answer = status(format!("2001:db8:1:{n:x}::1")).await;
        assert_eq!(answer, StatusCode::BAD_REQUEST, "{n}");
    }
    let answer = status("2001:db8:1:ffff::1".to_owned()).await;
    assert_eq!(answer, StatusCode::TOO_MANY_REQUESTS);
    let answer = status("2001:db8:2:ffff::1".to_owned()).await;
    assert_eq!(answer, StatusCode::BAD_REQUEST);

    // The same for the accounts: 12 a day.
    for n in 0..13 {
        let peer = format!("2001:db8:1:{n:x}::1");
        let answer = site.create_from(&peer, &format!("name{n}")).await;
        let status = [StatusCode::OK, StatusCode::TOO_MANY_REQUESTS][usize::from(n == 12)];
        assert_eq!(answer.status, status, "{n}");
    }
}

#[tokio::test]
async fn new_accounts_of_an_address() {
    let site = site();
    let here = "198.51.100.1";
    // What fails does not count as an account.
    for _ in 0..5 {
        let answer = site.create_from(here, "x").await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    }
    for name in ["one", "two", "three"] {
        site.create(name).await;
        // The same form again is not another account, not even after the third one.
        site.create(name).await;
        let taken = new_account(name, "another password");
        let answer = site.form("/create", &taken).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    }
    let answer = site.create_from(here, "four").await;
    assert_eq!(answer.status, StatusCode::TOO_MANY_REQUESTS);
    assert!(answer.body.contains("Too many new accounts today."));
    let answer = site.create_from("198.51.100.2", "four").await;
    assert_eq!(answer.status, StatusCode::OK);

    site.wait(DAY);
    site.create("five").await;
}

#[tokio::test]
async fn new_accounts_of_everybody() {
    let limits = Limits {
        accounts_total: 2,
        ..Limits::default()
    };
    let site = Site::with(limits, &[]);
    for (address, status) in [
        ("198.51.100.1", StatusCode::OK),
        ("198.51.100.2", StatusCode::OK),
        ("198.51.100.3", StatusCode::TOO_MANY_REQUESTS),
    ] {
        let name = address.replace('.', "-");
        let answer = site.create_from(address, &name).await;
        assert_eq!(answer.status, status, "{address}");
    }
    site.wait(DAY);
    let answer = site.create_from("198.51.100.3", "somebody").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(Limits::default().accounts_total, 200);
}

#[tokio::test]
async fn attempts_to_create() {
    let site = site();
    for _ in 0..30 {
        let answer = site.form("/create", &[]).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    }
    let answer = site.create_from("198.51.100.1", "somebody").await;
    assert_eq!(answer.status, StatusCode::TOO_MANY_REQUESTS);
    assert!(answer.body.contains("Too many attempts."));
    site.wait(15 * MINUTE);
    site.create("somebody").await;
}

#[tokio::test]
async fn the_calls_of_the_game_server_have_no_limit() {
    let site = site();
    site.create("somebody").await;
    for _ in 0..100 {
        let name = json!({ "username": "somebody" });
        let answer = site.call("/username_to_uuid", name).await;
        assert_eq!(answer.status, StatusCode::OK);
        let answer = site.call("/uuid_to_username", answer.json()).await;
        assert_eq!(answer.status, StatusCode::OK);
        let answer = site.verify(&json!({ "unique": 1 })).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    }
}
