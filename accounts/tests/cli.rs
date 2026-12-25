//! The program itself: the commands of the owner and the start of the service.

mod common;

use axum::http::StatusCode;
use common::{PASSWORD, Site};
use rusqlite::Connection;
use serde_json::json;
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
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

/// Runs a command with something in its standard input.
fn run_with(site: &Site, command: &[&str], input: &str) -> Output {
    let mut child = program(site.folder.path(), command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(input.as_bytes()).unwrap();
    drop(stdin);
    child.wait_with_output().unwrap()
}

/// Changes the accounts by hand: the commands use the clock of the machine.
fn update(site: &Site, changes: &str) {
    let db = Connection::open(site.folder.path().join("accounts.db")).unwrap();
    db.execute(&format!("UPDATE users SET {changes}"), [])
        .unwrap();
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

#[tokio::test]
async fn delete_due() {
    let site = Site::new();
    let mut uuids = Vec::new();
    for name in ["asked", "recent", "unused", "used", "Moderator1"] {
        site.create(name).await;
        uuids.push(uuid(&site, name).await.unwrap());
    }
    succeed(&site, &["rename", "moderator1", "Moderator"]);
    // The program sees them at another hour, so a day of difference is not exact.
    update(&site, "last_used = unixepoch() / 86400 - 729");
    update(
        &site,
        "last_used = 0 WHERE username IN ('unused', 'moderator')",
    );
    for (name, days) in [("asked", 15), ("recent", 13)] {
        site.delete(name, PASSWORD).await;
        let changes = format!("request_changed_at = unixepoch() - {days} * 86400");
        update(&site, &format!("{changes} WHERE username = '{name}'"));
    }

    let log = |output: Output| {
        assert!(output.status.success() && output.stdout.is_empty());
        String::from_utf8(output.stderr).unwrap()
    };
    let lines = log(run(&site, &["delete-due"]));
    let deleted = "accounts deleted: 1 that waited for it, 1 that nobody used";
    assert!(lines.contains(deleted), "{lines}");
    for private in ["asked", "unused", &uuids[0], &uuids[2]] {
        let rest = lines.replace("nobody used", "");
        assert!(!rest.contains(private), "{private}: {lines}");
    }
    let lines = log(run(&site, &["delete-due"]));
    let deleted = "accounts deleted: 0 that waited for it, 0 that nobody used";
    assert!(lines.contains(deleted), "{lines}");

    let list = succeed(&site, &["deleted"]);
    let mut listed: Vec<&str> = list.lines().collect();
    listed.sort_unstable();
    let mut expected = [&*uuids[0], &uuids[2]];
    expected.sort_unstable();
    assert_eq!(listed, expected);
    site.assert_not_in_files(&["asked", "unused"]);
    for (name, stays) in [("asked", false), ("recent", true), ("used", true)] {
        assert_eq!(uuid(&site, name).await.is_some(), stays, "{name}");
    }
    assert_eq!(uuid(&site, "moderator").await.as_ref(), Some(&uuids[4]));
}

/// The commands of the owner do not look at the wait.
#[tokio::test]
async fn rename_and_delete_an_account_that_waits() {
    let site = Site::new();
    let code = site.create("offensive").await;
    site.delete("offensive", PASSWORD).await;
    succeed(&site, &["rename", "offensive", "somebody"]);
    let answer = site.keep("somebody", &code, "a new password").await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);

    site.delete("somebody", "a new password").await;
    let before = uuid(&site, "somebody").await.unwrap();
    succeed(&site, &["delete", "somebody"]);
    assert_eq!(uuid(&site, "somebody").await, None);
    assert_eq!(succeed(&site, &["deleted"]).trim(), before);
}

/// What `ferrumland restore` does to not lose what came after the backup.
#[tokio::test]
async fn dates_of_a_backup() {
    let site = Site::new();
    let mut uuids = Vec::new();
    for name in ["one", "two", "three"] {
        site.create(name).await;
        uuids.push(uuid(&site, name).await.unwrap());
    }
    // 2026-12-24, the day of the tests.
    let print = |site: &Site| succeed(site, &["dates"]);
    let mut lines: Vec<String> = uuids
        .iter()
        .map(|uuid| format!("{uuid} 20811 0 -"))
        .collect();
    lines.sort();
    let backup = print(&site);
    assert_eq!(backup.lines().collect::<Vec<_>>(), lines);

    site.wait(common::DAY);
    site.delete("one", PASSWORD).await;
    site.delete("two", PASSWORD).await;
    site.wait(60);
    site.keep("two", PASSWORD, "a new password").await;
    let now = print(&site);
    let (asked, cancelled) = (
        common::START + common::DAY,
        common::START + common::DAY + 60,
    );
    assert!(now.contains(&format!("{} 20811 1 {asked}\n", uuids[0])));
    assert!(now.contains(&format!("{} 20812 0 {cancelled}\n", uuids[1])));

    // The restored data are the ones of the backup, without the third account.
    succeed(&site, &["delete", "three"]);
    update(
        &site,
        "last_used = 20811, delete_requested = 0, request_changed_at = NULL",
    );
    let merge = ["dates", "--merge"];
    let restored = print(&site);
    for (bad, line) in [
        (format!("{now}something\n"), 4),
        (format!("{} 20811 1 -\n{now}", uuids[0]), 1),
        (format!("\n{now}"), 1),
    ] {
        let message = format!("line {line} is not valid. Nothing was changed.");
        fail(&run_with(&site, &merge, &bad), &message);
        assert_eq!(print(&site), restored);
    }

    let mut backwards: Vec<&str> = now.lines().chain(backup.lines()).collect();
    backwards.reverse();
    for input in [&*now, &now, &backup, "", &backwards.join("\n")] {
        let output = run_with(&site, &merge, input);
        assert!(output.status.success(), "{output:?}");
        assert!(output.stdout.is_empty());
        let merged: Vec<&str> = now
            .lines()
            .filter(|line| !line.contains(&uuids[2]))
            .collect();
        assert_eq!(print(&site).lines().collect::<Vec<_>>(), merged);
    }
    let answer = site.sign_in("one", PASSWORD).await;
    assert!(answer.body.contains("Until 2027-01-08 (UTC)"));
    site.token("two", "a new password").await;
}

/// The one of the first version of the program, which had no dates.
#[test]
fn many_commands_open_an_old_database_at_once() {
    let folder = tempfile::tempdir().unwrap();
    let db = Connection::open(folder.path().join("accounts.db")).unwrap();
    let uuid = "67e55044-10b1-426f-9247-bb680e5fe0c8";
    db.execute_batch(&format!(
        "PRAGMA journal_mode = WAL;
        CREATE TABLE users (
            uuid TEXT NOT NULL PRIMARY KEY,
            username TEXT NOT NULL UNIQUE,
            display_username TEXT NOT NULL,
            pwhash TEXT NOT NULL,
            recovery_hash TEXT NOT NULL,
            created_at INTEGER NOT NULL
        ) STRICT;
        CREATE TABLE deleted (
            uuid TEXT NOT NULL PRIMARY KEY,
            deleted_at INTEGER NOT NULL
        ) STRICT;
        INSERT INTO users VALUES ('{uuid}', 'somebody', 'Somebody', 'x', 'x', 1);"
    ))
    .unwrap();
    drop(db);

    let children: Vec<_> = (0..8)
        .map(|_| {
            let mut command = program(folder.path(), &["dates"]);
            command.stdout(Stdio::piped()).stderr(Stdio::piped());
            command.spawn().unwrap()
        })
        .collect();
    for child in children {
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{output:?}");
        let printed = String::from_utf8(output.stdout).unwrap();
        let day = printed.strip_prefix(&format!("{uuid} ")).unwrap();
        let day = day.strip_suffix(" 0 -\n").unwrap();
        // The day of today, whichever it is.
        assert!(day.parse::<u32>().unwrap() > 20_800, "{printed}");
    }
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
    for command in [
        &["deleted"][..],
        &["delete", "somebody"],
        &["delete-due"],
        &["dates"],
    ] {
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
        for event in [
            "account created",
            "wrong name, password or recovery code",
            "closed",
        ] {
            assert!(lines.contains(event), "{event}: {lines}");
        }
        for private in ["somebody", PASSWORD, "wrong one", code, "203.0.113.99"] {
            assert!(!lines.contains(private), "{private}: {lines}");
        }
    }
}
