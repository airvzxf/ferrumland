//! What people do on the page.

mod common;

use axum::http::{Request, StatusCode, header};
use common::{Answer, PASSWORD, Site, new_account};
use ferrumland_accounts::limits::Limits;
use rusqlite::{Connection, types::FromSql};
use serde_json::json;
use std::sync::{Arc, Mutex};

const NEW: &str = "a new password";
const TAKEN: &str = "Somebody already has that name. Choose another one.";
const WRONG_CODE: &str = "The name or the recovery code is wrong.";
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
        for path in ["/create", "/password", "/recover"] {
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

    let delete = [("name", "somebody"), ("password", NEW), ("confirm", "yes")];
    let answer = site.form("/delete", &delete).await;
    assert_eq!(answer.status, StatusCode::OK);
    let answer = site.recover("somebody", &code, NEW).await;
    assert_error(&answer, WRONG_CODE);
}

/// Sends the same form from several threads, and gives the codes in the order
/// of the answers.
async fn send_at_once(site: &Arc<Site>, path: &'static str, form: &[(&str, &str)]) -> Vec<String> {
    let codes = Arc::new(Mutex::new(Vec::new()));
    let requests: Vec<_> = (0..4)
        .map(|_| {
            let (site, codes) = (site.clone(), codes.clone());
            let form: Vec<(String, String)> = form
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect();
            tokio::spawn(async move {
                let form: Vec<_> = form.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
                let answer = site.form(path, &form).await;
                assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
                codes.lock().unwrap().push(answer.code());
            })
        })
        .collect();
    for request in requests {
        request.await.unwrap();
    }
    Arc::into_inner(codes).unwrap().into_inner().unwrap()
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
    for path in ["/create", "/password", "/recover", "/delete"] {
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

#[tokio::test]
async fn deletion() {
    let site = Site::new();
    site.create("Somebody").await;
    let token = site.token("somebody", PASSWORD).await;
    let uuid = site
        .call("/username_to_uuid", json!({ "username": "somebody" }))
        .await
        .json()["uuid"]
        .clone();
    let delete = |password, confirm| {
        let site = &site;
        async move {
            let fields = [
                ("name", "somebody"),
                ("password", password),
                ("confirm", confirm),
            ];
            site.form("/delete", &fields).await
        }
    };

    let wrong = "The name or the password is wrong.";
    assert_error(&delete("wrong one", "yes").await, wrong);
    let not_checked = "You have to check the box to go on.";
    assert_error(&delete(PASSWORD, "").await, not_checked);
    assert_eq!(accounts(&site), 1);

    let answer = delete(PASSWORD, "yes").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(answer.body.contains(STAYS_CONNECTED));
    assert_eq!(accounts(&site), 0);
    assert_eq!(site.verify(&token).await.status, StatusCode::BAD_REQUEST);
    let old = site.sign_in("somebody", PASSWORD).await;
    assert_eq!(old.status, StatusCode::BAD_REQUEST);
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
            assert!(!answer.body.contains("{rules}"), "{path}");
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
