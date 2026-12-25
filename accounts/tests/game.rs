//! What the game asks, first with its own client.

mod common;

use authc::{AuthClient, AuthClientError, Scheme, Uuid};
use axum::http::{Request, StatusCode};
use common::{PASSWORD, Site, encode};
use ferrumland_accounts::{limits::Limits, service::Service, store::Store, web};
use serde_json::json;
use std::{
    sync::Arc,
    time::{Instant, SystemTime},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::oneshot,
};

#[tokio::test]
async fn the_client_of_the_game_agrees_with_the_page() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::create(folder.path(), Box::new(SystemTime::now)).unwrap();
    let clock = Box::new(Instant::now);
    let service = Arc::new(Service::new(store, Vec::new(), Limits::default(), clock));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let (stop, stopped) = oneshot::channel::<()>();
    let server = tokio::spawn(web::serve(listener, service, async {
        let _ = stopped.await;
    }));

    // A password with something else than ASCII, to see that both read it the same.
    let password = "contraseña & más";
    let form = encode(&[
        ("name", "Some_Body"),
        ("new_password", password),
        ("again", password),
        ("confirm", "yes"),
    ]);
    let request = format!(
        "POST /create HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Type: \
         application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{form}",
        form.len()
    );
    let mut connection = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    connection.write_all(request.as_bytes()).await.unwrap();
    let mut answer = String::new();
    connection.read_to_string(&mut answer).await.unwrap();
    assert!(answer.starts_with("HTTP/1.1 200 OK"), "{answer}");

    let authority = format!("localhost:{port}").parse().unwrap();
    let client = AuthClient::new(Scheme::HTTP, authority).unwrap();
    let token = client.sign_in("some_body", password).await.unwrap();
    let uuid = client.validate(token).await.unwrap();
    assert_eq!(client.uuid_to_username(uuid).await.unwrap(), "Some_Body");
    assert_eq!(client.username_to_uuid("SOME_body").await.unwrap(), uuid);

    for result in [
        client.validate(token).await.map(drop),
        client.sign_in("some_body", "another one").await.map(drop),
        client.username_to_uuid("nobody").await.map(drop),
        client.uuid_to_username(Uuid::nil()).await.map(drop),
    ] {
        assert!(
            matches!(result, Err(AuthClientError::ServerError(400, _))),
            "{result:?}"
        );
    }

    stop.send(()).unwrap();
    server.await.unwrap().unwrap();
}

#[tokio::test]
async fn ping_does_not_say_the_address() {
    let answer = Site::new().get("/ping").await;
    assert_eq!((answer.status, &*answer.body), (StatusCode::OK, "ok"));
}

#[tokio::test]
async fn the_answers_are_the_ones_of_the_original() {
    let site = Site::new();
    site.create("somebody").await;
    let wrong_password =
        "The username + password combination was incorrect or the user does not exist.";
    for (path, body, text) in [
        (
            "/generate_token",
            json!({ "username": "somebody", "password": "x" }),
            wrong_password,
        ),
        (
            "/generate_token",
            json!({ "username": "nobody", "password": "x" }),
            wrong_password,
        ),
        (
            "/generate_token",
            json!({ "username": "x", "password": "x" }),
            "The request was invalid in some form. Reason: Username must be between 3 and 32 \
             characters inclusive.",
        ),
        (
            "/generate_token",
            json!({ "username": "some body", "password": "x" }),
            "The request was invalid in some form. Reason: Illegal character in username.",
        ),
        (
            "/username_to_uuid",
            json!({ "username": "nobody" }),
            "That user does not exist.",
        ),
        (
            "/uuid_to_username",
            json!({ "uuid": Uuid::nil() }),
            "That user does not exist.",
        ),
        (
            "/verify",
            json!({ "token": { "unique": 1 } }),
            "The given token is invalid.",
        ),
    ] {
        let answer = site.call(path, body).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(answer.body, text, "{path}");
        let kind = &answer.headers["content-type"];
        assert_eq!(kind, "text/plain; charset=utf-8", "{path}");
    }
    for path in [
        "/generate_token",
        "/verify",
        "/username_to_uuid",
        "/uuid_to_username",
    ] {
        let answer = site.call(path, json!({ "something": "else" })).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{path}");
        assert!(answer.body.starts_with("Error decoding JSON: "), "{path}");
    }
}

#[tokio::test]
async fn accounts_are_made_only_on_the_page() {
    let site = Site::new();
    let body = json!({ "username": "somebody", "password": "x" });
    let answer = site.call("/register", body).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_token_works_once_and_for_a_minute() {
    let site = Site::new();
    site.create("somebody").await;

    let token = site.token("somebody", PASSWORD).await;
    site.wait(59);
    assert_eq!(site.verify(&token).await.status, StatusCode::OK);
    assert_eq!(site.verify(&token).await.status, StatusCode::BAD_REQUEST);

    let token = site.token("somebody", PASSWORD).await;
    site.wait(60);
    assert_eq!(site.verify(&token).await.status, StatusCode::BAD_REQUEST);
}

/// The game shows these texts as they come.
#[tokio::test]
async fn nobody_enters_with_an_account_that_waits_to_be_deleted() {
    let site = Site::new();
    site.create("somebody").await;
    let uuid = site
        .call("/username_to_uuid", json!({ "username": "somebody" }))
        .await;
    let token = site.token("somebody", PASSWORD).await;
    let deleted = site.delete("somebody", PASSWORD).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.body);

    let answer = site.verify(&token).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert_eq!(answer.body, "The given token is invalid.");
    let answer = site.sign_in("somebody", PASSWORD).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        answer.body,
        "This account is waiting to be deleted. Until 2027-01-07 (UTC) you can cancel it on the \
         page where you created it."
    );
    // The others do not learn that it waits.
    let answer = site.sign_in("somebody", "wrong one").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        answer.body,
        "The username + password combination was incorrect or the user does not exist."
    );

    // The game needs both for its bans.
    let name = site.call("/uuid_to_username", uuid.json()).await;
    assert_eq!(name.json()["username"], "somebody");
    let again = site.call("/username_to_uuid", name.json()).await;
    assert_eq!(again.json(), uuid.json());

    let kept = site.keep("somebody", PASSWORD, "a new password").await;
    assert_eq!(kept.status, StatusCode::OK, "{}", kept.body);
    assert_eq!(site.verify(&token).await.status, StatusCode::BAD_REQUEST);
    let token = site.token("somebody", "a new password").await;
    assert_eq!(site.verify(&token).await.status, StatusCode::OK);
}

#[tokio::test]
async fn big_bodies_are_refused() {
    let site = Site::new();
    for path in ["/generate_token", "/verify", "/create", "/delete", "/keep"] {
        let request =
            Request::post(path).header("content-type", "application/x-www-form-urlencoded");
        let answer = site.send(request, "x".repeat(8193)).await;
        assert_eq!(answer.status, StatusCode::PAYLOAD_TOO_LARGE, "{path}");
    }
}
