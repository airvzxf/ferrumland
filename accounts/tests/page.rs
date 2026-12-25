//! What people do on the page.

mod common;

use axum::http::{Request, StatusCode, header};
use common::{Answer, DAY, PASSWORD, START, Site, new_account};
use ferrumland_accounts::{limits::Limits, store::Due};
use rusqlite::{Connection, types::FromSql};
use serde_json::json;
use std::sync::{Arc, Mutex};

const NEW: &str = "a new password";
const TAKEN: &str = "Somebody already has that name. Choose another one.";
const WRONG_CODE: &str = "The name or the recovery code is wrong.";
const WRONG_SECRET: &str = "The name, the password or the recovery code is wrong.";
const NOTHING_TO_CANCEL: &str =
    "This account is not waiting to be deleted: there is nothing to cancel.";
const WAITS: &str = "This account is waiting to be deleted. Until January 7, 2027 (UTC) you can \
                     <a href=\"/keep?lang=en\">cancel it here</a>.";
const STAYS_CONNECTED: &str =
    "If the game is open with this account, it stays connected until you leave.";

#[track_caller]
fn assert_error(answer: &Answer, text: &str) {
    assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{}", answer.body);
    let error = format!("<p class=\"error\" role=\"alert\">{text}</p>");
    assert!(answer.body.contains(&error), "{}", answer.body);
}

/// Asks the database for one value.
fn select<T: FromSql>(site: &Site, what: &str) -> T {
    let db = Connection::open(site.folder.path().join("accounts.db")).unwrap();
    db.query_row(&format!("SELECT {what}"), [], |row| row.get(0))
        .unwrap()
}

/// How many accounts there are.
fn accounts(site: &Site) -> u32 { select(site, "count(*) FROM users") }

#[tokio::test]
async fn a_new_account_needs_good_data() {
    let site = Site::with(Limits::default(), &["badword"]);
    let good = [
        ("name", "somebody"),
        ("new_password", PASSWORD),
        ("again", PASSWORD),
        ("confirm", "yes"),
    ];
    for (field, value, error) in [
        ("name", "ab", "The name must have from 3 to 32 characters."),
        (
            "name",
            "some body",
            "The name can only have letters without accents, digits, - and _.",
        ),
        (
            "name",
            "Ad-Min",
            "That name is not allowed. Choose another one.",
        ),
        (
            "name",
            "my_BadWord",
            "That name is not allowed. Choose another one.",
        ),
        (
            "new_password",
            "short",
            "The password must have from 8 to 128 characters.",
        ),
        (
            "again",
            "correct house",
            "The two passwords are not the same. Write them again.",
        ),
        ("confirm", "", "You have to check the box to go on."),
    ] {
        let mut fields = good;
        fields
            .iter_mut()
            .find(|(name, _)| *name == field)
            .unwrap()
            .1 = value;
        assert_error(&site.form("/create", &fields).await, error);
    }
    // The browser does not send a box that is not checked.
    let answer = site.form("/create", &good[..3]).await;
    assert_error(&answer, "You have to check the box to go on.");
    assert_eq!(accounts(&site), 0);

    let answer = site.form("/create", &good).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.code().len(), "XXXXX-XXXXX-XXXXX-XXXXX".len());
    assert!(answer.body.contains("nobody can give you the account back"));
    assert_eq!(accounts(&site), 1);
}

#[tokio::test]
async fn weak_passwords_are_refused_with_the_reason() {
    let site = Site::new();
    let code = site.create("somebody").await;
    for (password, error) in [
        (
            "I am SomeBody",
            "The password cannot contain your user name: everybody sees it, so it is the first \
             thing that others try.",
        ),
        (
            "zzzzzzzzzz",
            "The password cannot be the same character all the time: it is very easy to guess.",
        ),
        (
            "Password123",
            "That password is one of the most common ones, the first that others try. Choose \
             another one.",
        ),
    ] {
        let fields = [
            ("name", "Somebody"),
            ("password", PASSWORD),
            ("code", &*code),
            ("new_password", password),
            ("again", password),
            ("confirm", "yes"),
        ];
        for path in ["/create", "/password", "/recover", "/keep"] {
            assert_error(&site.form(path, &fields).await, error);
        }
    }
    site.token("somebody", PASSWORD).await;
}

#[tokio::test]
async fn a_name_is_unique_without_looking_at_the_case() {
    let site = Site::new();
    site.create("Somebody").await;
    let answer = site.form("/create", &new_account("sOMEbODY", NEW)).await;
    assert_error(&answer, TAKEN);
}

#[tokio::test]
async fn the_form_of_a_new_account_can_come_twice() {
    let site = Site::new();
    let first = site.create("somebody").await;
    let second = site.create("somebody").await;
    let token = site.token("somebody", PASSWORD).await;
    site.wait(10 * 60 - 1);
    let third = site.create("Somebody").await;
    assert_eq!(accounts(&site), 1);
    // Only for who knows the password.
    let other = new_account("somebody", NEW);
    assert_error(&site.form("/create", &other).await, TAKEN);

    for old in [first, second] {
        assert_error(&site.recover("somebody", &old, NEW).await, WRONG_CODE);
    }
    let answer = site.recover("somebody", &third, NEW).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(site.verify(&token).await.status, StatusCode::BAD_REQUEST);

    site.wait(1);
    for password in [PASSWORD, NEW] {
        let form = new_account("somebody", password);
        assert_error(&site.form("/create", &form).await, TAKEN);
    }
}

#[tokio::test]
async fn the_form_of_a_recovery_can_come_twice() {
    let site = Site::new();
    let code = site.create("somebody").await;
    // Only the time of the recovery matters.
    site.wait(60 * 60);
    let first = site.recover("somebody", &code, NEW).await.code();
    let token = site.token("somebody", NEW).await;
    let second = site.recover("somebody", &code, NEW).await.code();
    site.wait(59);
    let third = site.recover("somebody", &code, NEW).await.code();
    // Only the code changes, so the token still works.
    assert_eq!(site.verify(&token).await.status, StatusCode::OK);

    // Only with the same code and the same password.
    assert_error(&site.recover("somebody", &code, PASSWORD).await, WRONG_CODE);
    for old in [&first, &second] {
        assert_error(&site.recover("somebody", old, NEW).await, WRONG_CODE);
    }
    site.wait(9 * 60);
    site.recover("somebody", &code, NEW).await.code();
    site.wait(1);
    assert_error(&site.recover("somebody", &code, NEW).await, WRONG_CODE);
    assert_error(&site.recover("somebody", &third, NEW).await, WRONG_CODE);
}

#[tokio::test]
async fn a_change_or_a_deletion_ends_the_time_to_repeat_a_form() {
    let site = Site::new();
    let code = site.create("somebody").await;
    site.recover("somebody", &code, PASSWORD).await.code();
    let change = [
        ("name", "somebody"),
        ("password", PASSWORD),
        ("new_password", NEW),
        ("again", NEW),
    ];
    let answer = site.form("/password", &change).await;
    assert_eq!(answer.status, StatusCode::OK);
    for password in [PASSWORD, NEW] {
        let form = new_account("somebody", password);
        assert_error(&site.form("/create", &form).await, TAKEN);
        let answer = site.recover("somebody", &code, password).await;
        assert_error(&answer, WRONG_CODE);
    }

    let answer = site.delete("somebody", NEW).await;
    assert_eq!(answer.status, StatusCode::OK);
    let answer = site.recover("somebody", &code, NEW).await;
    assert_error(&answer, WRONG_CODE);
}

/// The name is taken, also for who created the account and sends that form
/// again.
#[tokio::test]
async fn the_name_of_an_account_that_waits_is_taken() {
    let site = Site::new();
    site.create("somebody").await;
    site.delete("somebody", PASSWORD).await;
    for password in [PASSWORD, NEW] {
        let form = new_account("Somebody", password);
        assert_error(&site.form("/create", &form).await, TAKEN);
    }
    assert_eq!(accounts(&site), 1);
}

/// Sends the same form from several threads, and gives the codes in the order
/// of the answers.
async fn send_at_once(site: &Arc<Site>, path: &'static str, form: &[(&str, &str)]) -> Vec<String> {
    let answers = answers_at_once(site, path, form).await;
    answers.iter().map(Answer::code).collect()
}

/// The same, with the whole answers.
async fn answers_at_once(
    site: &Arc<Site>,
    path: &'static str,
    form: &[(&str, &str)],
) -> Vec<Answer> {
    let answers = Arc::new(Mutex::new(Vec::new()));
    let requests: Vec<_> = (0..4)
        .map(|_| {
            let (site, answers) = (site.clone(), answers.clone());
            let form: Vec<(String, String)> = form
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect();
            tokio::spawn(async move {
                let form: Vec<_> = form.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
                let answer = site.form(path, &form).await;
                assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
                answers.lock().unwrap().push(answer);
            })
        })
        .collect();
    for request in requests {
        request.await.unwrap();
    }
    Arc::into_inner(answers).unwrap().into_inner().unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn of_the_same_form_at_once_the_last_code_works() {
    let site = Arc::new(Site::new());
    for name in ["one", "two"] {
        let codes = send_at_once(&site, "/create", &new_account(name, PASSWORD)).await;
        let (last, others) = codes.split_last().unwrap();
        assert_eq!(others.len(), 3);
        for code in others {
            assert_error(&site.recover(name, code, NEW).await, WRONG_CODE);
        }

        let recovery = [
            ("name", name),
            ("code", last),
            ("new_password", NEW),
            ("again", NEW),
        ];
        let codes = send_at_once(&site, "/recover", &recovery).await;
        let (last, others) = codes.split_last().unwrap();
        for code in others {
            assert_error(&site.recover(name, code, PASSWORD).await, WRONG_CODE);
        }
        site.recover(name, last, PASSWORD).await.code();
    }
    assert_eq!(accounts(&site), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn deletions_and_cancellations_at_once_end_well() {
    let site = Arc::new(Site::new());
    let code = site.create("somebody").await;
    let delete = |secret| {
        [
            ("name", "somebody"),
            ("password", secret),
            ("confirm", "yes"),
        ]
    };
    let keep = |secret, new| {
        [
            ("name", "somebody"),
            ("password", secret),
            ("new_password", new),
            ("again", new),
        ]
    };
    // The same page for everybody.
    let same = |answers: &[Answer]| {
        assert_eq!(answers.len(), 4);
        assert!(answers.iter().all(|answer| answer.body == answers[0].body));
    };
    let answers = answers_at_once(&site, "/delete", &delete(PASSWORD)).await;
    same(&answers);
    assert!(answers[0].body.contains("Until January 7, 2027 (UTC)"));
    let answers = answers_at_once(&site, "/keep", &keep(PASSWORD, NEW)).await;
    same(&answers);
    assert!(answers[0].body.contains("You keep your account"));
    assert!(!answers[0].body.contains("<code>"));
    site.token("somebody", NEW).await;

    // With the code, the one of the last answer works.
    same(&answers_at_once(&site, "/delete", &delete(&code)).await);
    let codes = send_at_once(&site, "/keep", &keep(&code, PASSWORD)).await;
    let (last, others) = codes.split_last().unwrap();
    for code in others.iter().chain([&code]) {
        assert_error(&site.recover("somebody", code, NEW).await, WRONG_CODE);
    }
    site.recover("somebody", last, NEW).await.code();
}

/// 128 characters of 4 bytes, the longest that a password can be.
#[tokio::test]
async fn the_longest_passwords_fit() {
    let site = Site::new();
    let [first, second] = ["\u{1F600}\u{1F980}", "\u{1F980}\u{1F600}"].map(|s| s.repeat(64));
    let name = "a".repeat(32);
    let answer = site.form("/create", &new_account(&name, &first)).await;
    assert_eq!(answer.status, StatusCode::OK);
    let change = [
        ("name", &*name),
        ("password", &first),
        ("new_password", &second),
        ("again", &second),
    ];
    let answer = site.form("/password", &change).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    site.token(&name, &second).await;
}

#[tokio::test]
async fn an_error_keeps_the_fields_but_not_the_passwords() {
    let site = Site::new();
    let written = r#""><script>alert('x')</script>&"#;
    let secret = "do not show this";
    let fields = [
        ("name", written),
        ("password", secret),
        ("new_password", secret),
        ("again", secret),
        ("code", secret),
        ("confirm", written),
    ];
    for path in ["/create", "/password", "/recover", "/delete", "/keep"] {
        let answer = site.form(path, &fields).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{path}");
        let value = "value=\"&quot;&gt;&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt;&amp;\"";
        assert!(answer.body.contains(value), "{path}: {}", answer.body);
        assert!(!answer.body.contains("<script"), "{path}");
        assert!(!answer.body.contains(secret), "{path}");
        let box_kept = answer.body.contains("value=\"yes\" required checked");
        assert_eq!(box_kept, path == "/create" || path == "/delete", "{path}");
    }
}

#[tokio::test]
async fn change_of_password() {
    let site = Site::new();
    let code = site.create("somebody").await;
    let token = site.token("somebody", PASSWORD).await;
    let change = |old, new, again| {
        let site = &site;
        async move {
            let fields = [
                ("name", "somebody"),
                ("password", old),
                ("new_password", new),
                ("again", again),
            ];
            site.form("/password", &fields).await
        }
    };

    let wrong = "The name or the password is wrong.";
    assert_error(&change("wrong one", NEW, NEW).await, wrong);
    let different = "The two passwords are not the same. Write them again.";
    assert_error(&change(PASSWORD, NEW, PASSWORD).await, different);
    let short = "The password must have from 8 to 128 characters.";
    assert_error(&change(PASSWORD, "short", "short").await, short);

    let old_hash: String = select(&site, "pwhash FROM users");
    let answer = change(PASSWORD, NEW, NEW).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(answer.body.contains("Your password has changed"));
    assert!(answer.body.contains(STAYS_CONNECTED));
    site.assert_not_in_files(&[&old_hash]);

    assert_eq!(site.verify(&token).await.status, StatusCode::BAD_REQUEST);
    let old = site.sign_in("somebody", PASSWORD).await;
    assert_eq!(old.status, StatusCode::BAD_REQUEST);
    site.token("somebody", NEW).await;

    // The recovery code is still the same.
    let fields = [
        ("name", "somebody"),
        ("code", &*code),
        ("new_password", PASSWORD),
        ("again", PASSWORD),
    ];
    assert_eq!(site.form("/recover", &fields).await.status, StatusCode::OK);
}

#[tokio::test]
async fn recovery() {
    let site = Site::new();
    let code = site.create("somebody").await;
    site.create("another").await;
    let token = site.token("somebody", PASSWORD).await;

    for (name, code) in [
        ("another", &*code),
        ("nobody", &code),
        ("somebody", ""),
        ("somebody", PASSWORD),
    ] {
        assert_error(&site.recover(name, code, NEW).await, WRONG_CODE);
    }

    // As somebody would copy it from paper.
    let copied = code.to_lowercase().replace('-', " ").replace('0', "o");
    let answer = site.recover("SomeBody", &copied, NEW).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(answer.body.contains(STAYS_CONNECTED));
    let new_code = answer.code();
    assert_ne!(new_code, code);

    assert_eq!(site.verify(&token).await.status, StatusCode::BAD_REQUEST);
    let old = site.sign_in("somebody", PASSWORD).await;
    assert_eq!(old.status, StatusCode::BAD_REQUEST);
    site.token("somebody", NEW).await;

    assert_error(&site.recover("somebody", &code, PASSWORD).await, WRONG_CODE);
    let again = site.recover("somebody", &new_code, PASSWORD).await;
    assert_eq!(again.status, StatusCode::OK);
}

/// What the database says of the only account: the day of the last use, if it
/// waits to be deleted, and when that changed, both since the test started.
fn dates(site: &Site) -> (i64, bool, Option<i64>) {
    let dates = site.store().dates().unwrap();
    let [dates] = &dates[..] else {
        panic!("{dates:?}");
    };
    let start = i64::try_from(START).unwrap();
    (
        dates.last_used.unwrap() - start / (24 * 60 * 60),
        dates.delete_requested,
        dates.request_changed_at.map(|time| time - start),
    )
}

#[tokio::test]
async fn deletion() {
    let site = Site::new();
    let code = site.create("Somebody").await;
    let token = site.token("somebody", PASSWORD).await;
    let uuid = site
        .call("/username_to_uuid", json!({ "username": "somebody" }))
        .await
        .json()["uuid"]
        .clone();

    let answer = site.form("/delete", &[("password", PASSWORD)]).await;
    assert_error(&answer, "You have to check the box to go on.");
    for (name, secret) in [
        ("somebody", "wrong one"),
        ("somebody", ""),
        ("somebody", "AAAAA-AAAAA-AAAAA-AAAAA"),
        ("nobody", PASSWORD),
        ("nobody", &code),
    ] {
        assert_error(&site.delete(name, secret).await, WRONG_SECRET);
    }
    assert_eq!(dates(&site), (0, false, None));

    site.wait(DAY - 1);
    let answer = site.delete("somebody", PASSWORD).await;
    assert_eq!(answer.status, StatusCode::OK);
    for text in [
        "<h1>Your account will be deleted</h1>",
        "Until January 7, 2027 (UTC) you can <a href=\"/keep?lang=en\">cancel it here</a> with",
        "it stays connected until you leave or the server restarts.",
    ] {
        assert!(answer.body.contains(text), "{text}: {}", answer.body);
    }
    assert_eq!(dates(&site), (0, true, Some(86_399)));
    assert_eq!(site.verify(&token).await.status, StatusCode::BAD_REQUEST);

    // Again, with any of the two and on another day: nothing moves.
    site.wait(3 * DAY);
    let copied = code.to_lowercase().replace('-', " ").replace('0', "o");
    for secret in [PASSWORD, &code, &copied] {
        let again = site.delete("SOMEBODY", secret).await;
        assert_eq!(
            (again.status, again.body),
            (StatusCode::OK, answer.body.clone())
        );
        assert_eq!(dates(&site), (0, true, Some(86_399)));
    }

    // The rest is closed, and says why only to who has the password or the code.
    let change = |old| {
        [
            ("name", "somebody"),
            ("password", old),
            ("new_password", NEW),
            ("again", NEW),
        ]
    };
    let wrong = "The name or the password is wrong.";
    assert_error(&site.form("/password", &change("wrong one")).await, wrong);
    assert_error(&site.form("/password", &change(PASSWORD)).await, WAITS);
    assert_error(&site.recover("somebody", "wrong", NEW).await, WRONG_CODE);
    assert_error(&site.recover("somebody", &code, NEW).await, WAITS);
    assert_error(&site.delete("somebody", "wrong one").await, WRONG_SECRET);
    let answer = site.keep("somebody", "wrong one", NEW).await;
    assert_error(&answer, WRONG_SECRET);
    assert_eq!(dates(&site), (0, true, Some(86_399)));

    // Until the end of January 7.
    site.wait(11 * DAY);
    let nothing = Due {
        asked: 0,
        unused: 0,
    };
    assert_eq!(site.store().delete_due().unwrap(), nothing);
    assert_eq!(accounts(&site), 1);
    site.wait(1);
    let due = site.store().delete_due().unwrap();
    assert_eq!(due, Due {
        asked: 1,
        ..nothing
    });
    assert_eq!(accounts(&site), 0);

    let old = site.sign_in("somebody", PASSWORD).await;
    assert_eq!(old.status, StatusCode::BAD_REQUEST);
    assert!(!old.body.contains("waiting"), "{}", old.body);
    for secret in [PASSWORD, &code] {
        assert_error(&site.delete("somebody", secret).await, WRONG_SECRET);
        assert_error(&site.keep("somebody", secret, NEW).await, WRONG_SECRET);
    }
    let name = site
        .call("/uuid_to_username", json!({ "uuid": uuid }))
        .await;
    assert_eq!(name.status, StatusCode::BAD_REQUEST);

    // Only the uuid stays, also in the files of the database.
    let kept: String = select(&site, "uuid FROM deleted");
    assert_eq!(json!(kept), uuid);
    site.assert_not_in_files(&["Somebody", "somebody", "argon2id"]);

    // Somebody else can take the name, and gets another uuid.
    site.create("somebody").await;
    let next = site
        .call("/username_to_uuid", json!({ "username": "somebody" }))
        .await;
    assert_ne!(next.json()["uuid"], uuid);
}

/// With the password, the code of before still works, also for whoever stole
/// it.
#[tokio::test]
async fn the_page_to_cancel_prefers_the_code() {
    let site = Site::new();
    for (lang, sentence) in [
        (
            "en",
            "If you have your recovery code, use it: you will get a new one, and the old one will \
             stop working, in case somebody else knew it too.</p>",
        ),
        (
            "es",
            "Si tienes tu código de recuperación, úsalo: recibirás uno nuevo y el anterior dejará \
             de servir, por si otra persona también lo sabía.</p>",
        ),
    ] {
        let page = site.get(&format!("/keep?lang={lang}")).await;
        assert!(page.body.contains(sentence), "{lang}: {}", page.body);
    }
}

#[tokio::test]
async fn cancellation_with_the_password() {
    let site = Site::new();
    let code = site.create("somebody").await;
    assert_error(
        &site.keep("somebody", PASSWORD, NEW).await,
        NOTHING_TO_CANCEL,
    );
    assert_error(&site.keep("somebody", &code, NEW).await, NOTHING_TO_CANCEL);
    let answer = site.keep("somebody", "wrong one", NEW).await;
    assert_error(&answer, WRONG_SECRET);

    site.delete("somebody", &code).await;
    // Until the last second.
    site.wait(15 * DAY - 1);
    for secret in [PASSWORD, &code] {
        let answer = site.keep("somebody", secret, PASSWORD).await;
        let same = "The new password has to be different from the one of now.";
        assert_error(&answer, same);
    }
    // It does not say to anybody else which one is the current one.
    let answer = site.keep("somebody", "wrong one", PASSWORD).await;
    assert_error(&answer, WRONG_SECRET);
    let old_hash: String = select(&site, "pwhash FROM users");
    let answer = site.keep("SomeBody", PASSWORD, NEW).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    assert!(answer.body.contains("<h1>You keep your account</h1>"));
    let warning = "somebody knew your password or your recovery code: change the password \
                   wherever you use the same one.";
    assert!(answer.body.contains(warning), "{}", answer.body);
    // Who only has the password does not get what opens the account for ever.
    for text in ["<code>", "Your recovery code"] {
        assert!(!answer.body.contains(text), "{}", answer.body);
    }
    assert_eq!(dates(&site), (14, false, Some(15 * 86_400 - 1)));
    site.assert_not_in_files(&[&old_hash]);

    // The same form again, for 10 minutes.
    for _ in 0..2 {
        let again = site.keep("somebody", PASSWORD, NEW).await;
        assert_eq!((again.status, &again.body), (StatusCode::OK, &answer.body));
        site.wait(10 * 60 - 1);
    }
    for (secret, new, error) in [
        (PASSWORD, "another one", WRONG_SECRET),
        (PASSWORD, NEW, WRONG_SECRET),
        (NEW, "another one", NOTHING_TO_CANCEL),
        (&code, NEW, NOTHING_TO_CANCEL),
    ] {
        assert_error(&site.keep("somebody", secret, new).await, error);
    }

    let nothing = Due {
        asked: 0,
        unused: 0,
    };
    assert_eq!(site.store().delete_due().unwrap(), nothing);
    let old = site.sign_in("somebody", PASSWORD).await;
    assert_eq!(old.status, StatusCode::BAD_REQUEST);
    site.token("somebody", NEW).await;
    // The code did not change, and the old password cannot ask for it again.
    assert_error(&site.delete("somebody", PASSWORD).await, WRONG_SECRET);
    site.recover("somebody", &code, PASSWORD).await.code();
}

#[tokio::test]
async fn cancellation_with_the_code() {
    let site = Site::new();
    let code = site.create("somebody").await;
    site.delete("somebody", PASSWORD).await;
    let copied = code.to_lowercase().replace('-', " ").replace('0', "o");
    let answer = site.keep("somebody", &copied, NEW).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    assert!(answer.body.contains("<h1>You keep your account</h1>"));
    let first = answer.code();
    assert_ne!(first, code);
    // In the same second, but after the request.
    assert_eq!(dates(&site), (0, false, Some(1)));

    let second = site.keep("somebody", &code, NEW).await.code();
    let answer = site.keep("somebody", &code, "another one").await;
    assert_error(&answer, WRONG_SECRET);
    // The old password was not what cancelled it.
    let answer = site.keep("somebody", PASSWORD, NEW).await;
    assert_error(&answer, WRONG_SECRET);
    for old in [&code, &first] {
        assert_error(&site.recover("somebody", old, NEW).await, WRONG_CODE);
        assert_error(&site.delete("somebody", old).await, WRONG_SECRET);
    }
    site.token("somebody", NEW).await;

    // It can wait again, and a form of before does not cancel that.
    let answer = site.delete("somebody", &second).await;
    assert_eq!(answer.status, StatusCode::OK);
    let answer = site.keep("somebody", &code, NEW).await;
    assert_error(&answer, WRONG_SECRET);
    assert_eq!(dates(&site), (0, true, Some(2)));
    let third = site.keep("somebody", &second, PASSWORD).await.code();
    site.wait(10 * 60);
    let answer = site.keep("somebody", &second, PASSWORD).await;
    assert_error(&answer, WRONG_SECRET);
    site.recover("somebody", &third, NEW).await.code();
}

/// The day of the page is the least that we promise: until the job of the night
/// deletes the account, there is time.
#[tokio::test]
async fn a_late_cancellation_works() {
    for by_code in [false, true] {
        let site = Site::new();
        let code = site.create("somebody").await;
        site.create("another").await;
        for name in ["somebody", "another"] {
            site.delete(name, PASSWORD).await;
        }
        // At 09:59 of January 8. The job runs at 10:00.
        site.wait(15 * DAY + 10 * 60 * 60 - 60);
        let secret = if by_code { &*code } else { PASSWORD };
        let answer = site.keep("somebody", secret, NEW).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
        assert!(answer.body.contains("<h1>You keep your account</h1>"));
        assert_eq!(answer.body.contains("<code>"), by_code);

        site.wait(60);
        let due = |asked| Due { asked, unused: 0 };
        assert_eq!(site.store().delete_due().unwrap(), due(1));
        let cancelled = 15 * 86_400 + 36_000 - 60;
        assert_eq!(dates(&site), (15, false, Some(cancelled)));
        site.wait(30 * DAY);
        assert_eq!(site.store().delete_due().unwrap(), due(0));
        site.token("somebody", NEW).await;
    }
}

/// A password can look like a recovery code.
#[tokio::test]
async fn a_password_like_a_code() {
    let site = Site::new();
    let password = "0123456789ABCDEFGHJK";
    let answer = site
        .form("/create", &new_account("somebody", password))
        .await;
    let code = answer.code();
    let deleted = site.delete("somebody", password).await;
    assert_eq!(deleted.status, StatusCode::OK);
    // As the password it is exact, and not as people copy a code.
    let answer = site.keep("somebody", &password.to_lowercase(), NEW).await;
    assert_error(&answer, WRONG_SECRET);
    let answer = site.keep("somebody", password, NEW).await;
    assert!(!answer.body.contains("<code>"), "{}", answer.body);
    site.recover("somebody", &code, PASSWORD).await.code();
}

#[tokio::test]
async fn what_counts_as_use() {
    let site = Site::new();
    let code = site.create("somebody").await;
    let used = || dates(&site).0;
    assert_eq!(used(), 0);

    site.wait(DAY);
    site.sign_in("somebody", "wrong one").await;
    assert_error(&site.delete("somebody", "wrong one").await, WRONG_SECRET);
    assert_eq!(used(), 0);
    site.token("somebody", PASSWORD).await;
    assert_eq!(used(), 1);

    site.wait(DAY);
    let change = [
        ("name", "somebody"),
        ("password", PASSWORD),
        ("new_password", NEW),
        ("again", NEW),
    ];
    let answer = site.form("/password", &change).await;
    assert_eq!((answer.status, used()), (StatusCode::OK, 2));

    site.wait(DAY);
    let code = site.recover("somebody", &code, PASSWORD).await.code();
    assert_eq!(used(), 3);

    site.wait(DAY);
    site.delete("somebody", PASSWORD).await;
    site.sign_in("somebody", PASSWORD).await;
    assert_eq!(used(), 3);
    site.wait(DAY);
    site.keep("somebody", &code, NEW).await.code();
    assert_eq!(used(), 5);
}

#[tokio::test]
async fn the_wait_in_spanish() {
    let site = Site::new();
    let title = |answer: &Answer| {
        let (_, rest) = answer.body.split_once("<h1>").unwrap();
        rest.split_once("</h1>").unwrap().0.to_owned()
    };
    let page = site.get("/delete?lang=es").await;
    assert!(page.body.contains("Contraseña o código de recuperación"));
    assert!(page.body.contains("después de 14 días"));
    let page = site.get("/keep?lang=es").await;
    assert_eq!(title(&page), "Cancela el borrado de tu cuenta");
    assert!(page.body.contains("action=\"/keep?lang=es\""));
    let page = site.get("/?lang=es").await;
    assert!(page.body.contains("href=\"/keep?lang=es\""));

    let code = site.create("somebody").await;
    let fields = [
        ("name", "somebody"),
        ("password", PASSWORD),
        ("code", &*code),
        ("new_password", NEW),
        ("again", NEW),
        ("confirm", "yes"),
    ];
    let answer = site.form("/keep?lang=es", &fields).await;
    let nothing = "Esta cuenta no está esperando a que la borremos: no hay nada que cancelar.";
    assert_error(&answer, nothing);
    let answer = site.form("/delete?lang=es", &fields).await;
    assert_eq!(title(&answer), "Tu cuenta se va a borrar");
    let until = "Hasta el 7 de enero de 2027 (hora UTC) puedes <a \
                 href=\"/keep?lang=es\">cancelarlo aquí</a> con";
    assert!(answer.body.contains(until), "{}", answer.body);
    let connected = "sigue conectado hasta que salgas o se reinicie el servidor.";
    assert!(answer.body.contains(connected), "{}", answer.body);
    for path in ["/password?lang=es", "/recover?lang=es"] {
        assert_error(
            &site.form(path, &fields).await,
            "Esta cuenta está esperando a que la borremos. Hasta el 7 de enero de 2027 (hora UTC) \
             puedes <a href=\"/keep?lang=es\">cancelarlo aquí</a>.",
        );
    }
    let mut wrong = fields;
    wrong[1].1 = "wrong one";
    let answer = site.form("/keep?lang=es", &wrong).await;
    let error = "El nombre, la contraseña o el código de recuperación no son correctos.";
    assert_error(&answer, error);
    let mut same = fields;
    (same[3].1, same[4].1) = (PASSWORD, PASSWORD);
    let answer = site.form("/keep?lang=es", &same).await;
    let error = "La contraseña nueva tiene que ser distinta de la actual.";
    assert_error(&answer, error);
    let answer = site.form("/keep?lang=es", &fields).await;
    assert_eq!(title(&answer), "Conservas tu cuenta");
    let warning = "alguien sabía tu contraseña o tu código de recuperación: cambia la contraseña \
                   en todos los sitios donde uses la misma.";
    assert!(answer.body.contains(warning), "{}", answer.body);
}

#[tokio::test]
async fn language() {
    let site = Site::new();
    let title = async |path: &str, accept: &str| {
        let request = Request::get(path).header(header::ACCEPT_LANGUAGE, accept);
        let body = site.send(request, String::new()).await.body;
        let (_, rest) = body.split_once("<h1>").unwrap();
        rest.split_once("</h1>").unwrap().0.to_owned()
    };
    let (english, spanish) = (
        "Create your Ferrumland account",
        "Crea tu cuenta de Ferrumland",
    );
    assert_eq!(title("/", "es-MX,es;q=0.9,en;q=0.8").await, spanish);
    assert_eq!(title("/", "de").await, english);
    assert_eq!(title("/?lang=en", "es").await, english);
    assert_eq!(title("/?lang=es", "en").await, spanish);
    assert_eq!(title("/?lang=xx", "es").await, spanish);

    // A form keeps the language, also after an error.
    let page = site.get("/?lang=es").await.body;
    assert!(page.contains("<html lang=\"es\">"));
    assert!(page.contains("action=\"/create?lang=es\""));
    let answer = site.form("/create?lang=es", &[]).await;
    assert_error(&answer, "El nombre debe tener de 3 a 32 caracteres.");
    assert!(answer.body.contains("href=\"/create?lang=en\""));
}

#[tokio::test]
async fn every_answer_has_the_headers() {
    let site = Site::new();
    let mut answers = Vec::new();
    for lang in ["en", "es"] {
        for page in [
            "/",
            "/create",
            "/password",
            "/recover",
            "/delete",
            "/keep",
            "/rules",
            "/privacy",
        ] {
            let path = format!("{page}?lang={lang}");
            let answer = site.get(&path).await;
            assert_eq!(answer.status, StatusCode::OK, "{path}");
            for part in [
                &*format!("<html lang=\"{lang}\">"),
                &*format!("href=\"/rules?lang={lang}\""),
                &*format!("href=\"/privacy?lang={lang}\""),
                "href=\"https://github.com/airvzxf/ferrumland\"",
                "href=\"https://veloren.net\"",
            ] {
                assert!(answer.body.contains(part), "{part} is not in {path}");
            }
            assert!(!answer.body.contains(['{', '}']), "{path}");
            answers.push((path, answer));
        }
    }
    let create = [
        ("name", "somebody"),
        ("new_password", PASSWORD),
        ("again", PASSWORD),
        ("confirm", "yes"),
    ];
    answers.push(("a new account".into(), site.form("/create", &create).await));
    answers.push(("a bad form".into(), site.form("/create", &[]).await));
    answers.push(("ping".into(), site.get("/ping").await));
    answers.push(("not found".into(), site.get("/nothing").await));
    answers.push(("bad method".into(), site.form("/rules", &[]).await));
    answers.push(("bad call".into(), site.call("/verify", json!(1)).await));

    for (what, answer) in answers {
        let get = |name: header::HeaderName| answer.headers[name].to_str().unwrap();
        assert_eq!(
            get(header::CONTENT_SECURITY_POLICY),
            "default-src 'none'; style-src 'self'; form-action 'self'; base-uri 'none'; \
             frame-ancestors 'none'",
            "{what}"
        );
        assert_eq!(get(header::X_CONTENT_TYPE_OPTIONS), "nosniff", "{what}");
        assert_eq!(get(header::REFERRER_POLICY), "no-referrer", "{what}");
        assert_eq!(get(header::CACHE_CONTROL), "no-store", "{what}");
        assert!(!answer.headers.contains_key(header::SET_COOKIE), "{what}");
    }

    let style = site.get("/style.css").await;
    assert_eq!(
        style.headers[header::CONTENT_TYPE],
        "text/css; charset=utf-8"
    );
    assert_eq!(style.headers[header::CACHE_CONTROL], "public, max-age=3600");
    assert!(style.headers.contains_key(header::CONTENT_SECURITY_POLICY));
}

#[tokio::test]
async fn forms_of_other_sites_are_refused() {
    let site = Site::new();
    for (from, status) in [
        ("cross-site", StatusCode::FORBIDDEN),
        ("same-site", StatusCode::FORBIDDEN),
        ("same-origin", StatusCode::BAD_REQUEST),
        ("none", StatusCode::BAD_REQUEST),
    ] {
        let request = Request::post("/delete")
            .header("sec-fetch-site", from)
            .header("content-type", "application/x-www-form-urlencoded");
        assert_eq!(
            site.send(request, String::new()).await.status,
            status,
            "{from}"
        );
    }
    // A link in another site is fine.
    let request = Request::get("/").header("sec-fetch-site", "cross-site");
    assert_eq!(
        site.send(request, String::new()).await.status,
        StatusCode::OK
    );
}
