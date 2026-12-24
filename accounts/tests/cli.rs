//! The program itself: the commands of the owner and the start of the service.

mod common;

use axum::http::StatusCode;
use common::{PASSWORD, Site};
use serde_json::json;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn program(folder: &Path, command: &[&str]) -> Command {
    let mut program = Command::new(env!("CARGO_BIN_EXE_ferrumland-accounts"));
    program.args(command).arg("--data").arg(folder);
    program.env_remove("RUST_LOG");
    program
}

fn run(site: &Site, command: &[&str]) -> Output {
    program(site.folder.path(), command).output().unwrap()
}

/// Runs a command that works, and gives what it prints.
#[track_caller]
fn succeed(site: &Site, command: &[&str]) -> String {
    let output = run(site, command);
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{command:?}: {errors}");
    String::from_utf8(output.stdout).unwrap()
}

#[track_caller]
fn fail(output: &Output, message: &str) {
    let errors = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{errors}");
    assert!(errors.contains(message), "{errors}");
    assert!(output.stdout.is_empty());
}

async fn uuid(site: &Site, name: &str) -> Option<String> {
    let body = json!({ "username": name });
    let answer = site.call("/username_to_uuid", body).await;
    (answer.status == StatusCode::OK).then(|| answer.json()["uuid"].as_str().unwrap().to_owned())
}

#[tokio::test]
async fn rename() {
    let site = Site::new();
    site.create("Offensive").await;
    site.create("another").await;
    let before = uuid(&site, "offensive").await;
    let token = site.token("offensive", PASSWORD).await;

    let taken = run(&site, &["rename", "offensive", "ANOTHER"]);
    fail(&taken, "That username is already taken.");
    fail(&run(&site, &["rename", "offensive", "a b"]), "Illegal");
    let unknown = run(&site, &["rename", "nobody", "somebody"]);
    fail(&unknown, "That user does not exist.");

    succeed(&site, &["rename", "offensive", "Some-Body"]);
    site.assert_not_in_files(&["offensive", "Offensive"]);
    assert_eq!(site.verify(&token).await.status, StatusCode::OK);
    assert_eq!(uuid(&site, "some-body").await, before);
    assert_eq!(uuid(&site, "offensive").await, None);
    let name = site
        .call("/uuid_to_username", json!({ "uuid": before }))
        .await;
    assert_eq!(name.json()["username"], "Some-Body");
    site.token("some-body", PASSWORD).await;
    // Only the case.
    succeed(&site, &["rename", "some-body", "SOME-BODY"]);
    // The page refuses this one, because it looks official.
    succeed(&site, &["rename", "some-body", "Ferrumland"]);
    assert_eq!(uuid(&site, "ferrumland").await, before);
}

#[tokio::test]
async fn delete_and_the_list() {
    let site = Site::new();
    let mut uuids = Vec::new();
    for name in ["one", "two", "three"] {
        site.create(name).await;
        uuids.push(uuid(&site, name).await.unwrap());
    }
    let token = site.token("one", PASSWORD).await;
    assert_eq!(succeed(&site, &["deleted"]), "");

    for name in ["one", "TWO", "three"] {
        assert_eq!(succeed(&site, &["delete", name]), "");
    }
    fail(&run(&site, &["delete", "one"]), "That user does not exist.");
    site.assert_not_in_files(&["three", "argon2id"]);
    // The service runs in another process, and knows it at once.
    assert_eq!(site.verify(&token).await.status, StatusCode::BAD_REQUEST);
    let answer = site.sign_in("one", PASSWORD).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);

    let listed = |site: &Site| {
        let mut lines: Vec<String> = succeed(site, &["deleted"])
            .lines()
            .map(str::to_owned)
            .collect();
        lines.sort();
        lines
    };
    uuids.sort();
    assert_eq!(listed(&site), uuids);

    let nobody = "00000000-0000-0000-0000-000000000000";
    let wrong = run(&site, &["deleted", "--clear", &uuids[0], nobody]);
    fail(&wrong, nobody);
    assert_eq!(listed(&site), uuids);
    let clear = ["deleted", "--clear", &uuids[0], &uuids[1]];
    assert_eq!(succeed(&site, &clear), "");
    assert_eq!(listed(&site), uuids[2..]);
}

/// A restored backup has the accounts that were deleted after it.
#[tokio::test]
async fn delete_again_after_a_backup() {
    let site = Site::new();
    let mut uuids = Vec::new();
    for name in ["gone", "stays", "cleared"] {
        site.create(name).await;
        uuids.push(uuid(&site, name).await.unwrap());
    }
    let token = site.token("gone", PASSWORD).await;
    succeed(&site, &["delete", "cleared"]);

    // One that the backup brought back, one that is in the list already, and one
    // that was created and deleted after the backup.
    let unknown = "00000000-0000-0000-0000-000000000000";
    let add = ["deleted", "--add", &uuids[0], &uuids[2], unknown];
    for _ in 0..2 {
        assert_eq!(succeed(&site, &add), "");
        let list = succeed(&site, &["deleted"]);
        let mut listed: Vec<&str> = list.lines().collect();
        listed.sort_unstable();
        let mut expected = [&uuids[0], &uuids[2], unknown];
        expected.sort_unstable();
        assert_eq!(listed, expected);
    }
    site.assert_not_in_files(&["gone"]);
    assert_eq!(site.verify(&token).await.status, StatusCode::BAD_REQUEST);
    site.token("stays", PASSWORD).await;

    let both = ["deleted", "--add", unknown, "--clear", unknown];
    assert_eq!(run(&site, &both).status.code(), Some(2));
}

/// Nobody can prove whose an account is, so the owner cannot give one away.
#[tokio::test]
async fn there_is_no_command_to_recover_an_account() {
    let site = Site::new();
    site.create("somebody").await;
    let output = run(&site, &["recovery", "somebody"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    site.token("somebody", PASSWORD).await;
}

#[test]
fn a_wrong_folder_is_not_an_empty_database() {
    let folder = tempfile::tempdir().unwrap();
    for command in [&["deleted"][..], &["delete", "somebody"]] {
        let output = program(folder.path(), command).output().unwrap();
        fail(&output, "cannot open the data");
    }
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}

#[test]
fn the_service_needs_the_banned_words_that_it_is_given() {
    let folder = tempfile::tempdir().unwrap();
    let words = folder.path().join("words.ron");
    let start = || {
        let words = words.to_str().unwrap();
        let command = ["serve", "--listen", "127.0.0.1:0", "--banned-words", words];
        program(folder.path(), &command).output().unwrap()
    };
    fail(&start(), "cannot read the banned words");
    fs::write(&words, "not a list").unwrap();
    fail(&start(), "cannot read the banned words");
}

/// The whole life of the program, and what it writes in the log.
#[cfg(unix)]
#[test]
fn serves_until_it_is_told_to_stop() {
    use common::encode;
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpStream,
        os::unix::fs::PermissionsExt,
        process::Stdio,
    };

    for signal in ["-TERM", "-INT"] {
        let folder = tempfile::tempdir().unwrap();
        let data = folder.path().join("data");
        let words = folder.path().join("words.ron");
        fs::write(&words, "[\"badword\", \"another\"]").unwrap();
        let words = words.to_str().unwrap();
        let command = ["serve", "--listen", "127.0.0.1:0", "--banned-words", words];
        let mut service = program(&data, &command)
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut log = BufReader::new(service.stderr.take().unwrap());
        let mut lines = String::new();
        log.read_line(&mut lines).unwrap();
        let (_, address) = lines.trim().split_once("listening on ").unwrap();
        let address = address.to_owned();

        let post = |path: &str, fields: &[(&str, &str)]| {
            let form = encode(fields);
            let mut connection = TcpStream::connect(&address).unwrap();
            write!(
                connection,
                "POST {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nX-Real-IP: \
                 203.0.113.99\r\nContent-Type: \
                 application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{form}",
                form.len()
            )
            .unwrap();
            let mut answer = String::new();
            connection.read_to_string(&mut answer).unwrap();
            answer
        };
        let create = |name| {
            let fields = [
                ("name", name),
                ("new_password", PASSWORD),
                ("again", PASSWORD),
                ("confirm", "yes"),
            ];
            post("/create", &fields)
        };
        assert!(create("BadWord").starts_with("HTTP/1.1 400"));
        let created = create("somebody");
        assert!(created.starts_with("HTTP/1.1 200"), "{created}");
        let (_, code) = created.split_once("<code>").unwrap();
        let (code, _) = code.split_once("</code>").unwrap();
        let wrong = [
            ("name", "somebody"),
            ("password", "wrong one"),
            ("confirm", "yes"),
        ];
        assert!(post("/delete", &wrong).starts_with("HTTP/1.1 400"));

        // It has the hashes of everybody: only its user can read it.
        for file in ["accounts.db", "accounts.db-wal"] {
            let mode = fs::metadata(data.join(file)).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "{file}");
        }

        // A connection that asks for nothing does not keep it open.
        let _idle = TcpStream::connect(&address).unwrap();
        let pid = service.id().to_string();
        let killed = Command::new("kill").args([signal, &pid]).status().unwrap();
        assert!(killed.success());
        assert!(service.wait().unwrap().success(), "{signal}");

        log.read_to_string(&mut lines).unwrap();
        for event in ["account created", "wrong name or password", "closed"] {
            assert!(lines.contains(event), "{event}: {lines}");
        }
        for private in ["somebody", PASSWORD, "wrong one", code, "203.0.113.99"] {
            assert!(!lines.contains(private), "{private}: {lines}");
        }
    }
}
