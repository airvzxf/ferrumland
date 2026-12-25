//! The web page: forms on the server, without scripts or cookies.

use crate::{
    dates::Day,
    error::Error,
    names,
    service::{Code, Service},
    texts::{Lang, Section, Texts},
    web::{App, Caller},
};
use axum::{
    Form, Router,
    extract::State,
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use std::sync::Arc;

pub fn router() -> Router<Arc<Service>> {
    let show = |form: View| get(async move |lang: Lang| show(form, lang, &Fields::default(), None));
    Router::new()
        .route("/", show(CREATE))
        // The browser asks for it with GET when somebody changes the language after an error.
        .route("/create", show(CREATE).post(create))
        .route("/password", show(PASSWORD).post(password))
        .route("/recover", show(RECOVER).post(recover))
        .route("/delete", show(DELETE).post(delete))
        .route("/keep", show(KEEP).post(keep))
        .route("/rules", get(rules))
        .route("/privacy", get(privacy))
        .route("/style.css", get(style))
        .fallback(not_found)
}

/// What the forms send. Each one uses some of them, and the rest stay empty.
/// It has passwords, so it has no `Debug` that could take them to the log.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct Fields {
    name: String,
    /// The current one. To delete the account or keep it, also the recovery
    /// code.
    password: String,
    new_password: String,
    again: String,
    code: String,
    /// The box: empty when it is not checked.
    confirm: String,
}

/// One of the forms.
#[derive(Clone, Copy)]
struct View {
    path: &'static str,
    texts: fn(&Texts) -> &Section,
    inputs: fn(Lang, &Fields) -> String,
}

const CREATE: View = View {
    path: "/create",
    texts: |t| &t.create,
    inputs: |lang, fields| {
        let t = lang.texts();
        let accept = t
            .accept
            .replace("{rules}", &link("/rules", lang))
            .replace("{privacy}", &link("/privacy", lang));
        new_name_input(t, fields)
            + &new_password_inputs(t, t.first_password)
            + &checkbox(&accept, fields)
    },
};

const PASSWORD: View = View {
    path: "/password",
    texts: |t| &t.password,
    inputs: |lang, fields| {
        let t = lang.texts();
        name_input(t, fields)
            + &password_input(t.current_password)
            + &new_password_inputs(t, t.new_password)
    },
};

const RECOVER: View = View {
    path: "/recover",
    texts: |t| &t.recover,
    inputs: |lang, fields| {
        let t = lang.texts();
        let label = t.code;
        name_input(t, fields)
            + &format!(
                r#"<label for="code">{label}</label>
<input id="code" name="code" autocomplete="off" autocapitalize="characters" spellcheck="false" required>
"#
            )
            + &new_password_inputs(t, t.new_password)
    },
};

const DELETE: View = View {
    path: "/delete",
    texts: |t| &t.delete,
    inputs: |lang, fields| {
        let t = lang.texts();
        name_input(t, fields) + &password_input(t.password_or_code) + &checkbox(t.confirm, fields)
    },
};

const KEEP: View = View {
    path: "/keep",
    texts: |t| &t.keep,
    inputs: |lang, fields| {
        let t = lang.texts();
        name_input(t, fields)
            + &password_input(t.password_or_code)
            + &new_password_inputs(t, t.new_password)
    },
};

fn name_input(t: &Texts, fields: &Fields) -> String {
    let label = t.name;
    let value = escape(&fields.name);
    format!(
        r#"<label for="name">{label}</label>
<input id="name" name="name" value="{value}" autocomplete="username" autocapitalize="none" spellcheck="false" required>
"#
    )
}

fn new_name_input(t: &Texts, fields: &Fields) -> String {
    let (label, hint) = (t.name, t.name_hint);
    let value = escape(&fields.name);
    format!(
        r#"<label for="name">{label}</label>
<input id="name" name="name" value="{value}" autocomplete="username" autocapitalize="none" spellcheck="false" aria-describedby="name-hint" required>
<p class="hint" id="name-hint">{hint}</p>
"#
    )
}

fn password_input(label: &str) -> String {
    format!(
        r#"<label for="password">{label}</label>
<input id="password" name="password" type="password" autocomplete="current-password" required>
"#
    )
}

/// They have no `maxlength`: the browser would cut a longer password without a
/// word, and the player would not know the one that the account has.
fn new_password_inputs(t: &Texts, label: &str) -> String {
    let (hint, again) = (t.password_hint, t.again);
    format!(
        r#"<label for="new_password">{label}</label>
<input id="new_password" name="new_password" type="password" autocomplete="new-password" aria-describedby="password-hint" required>
<p class="hint" id="password-hint">{hint}</p>
<label for="again">{again}</label>
<input id="again" name="again" type="password" autocomplete="new-password" required>
"#
    )
}

fn checkbox(label: &str, fields: &Fields) -> String {
    let checked = if fields.confirm.is_empty() {
        ""
    } else {
        " checked"
    };
    format!(
        r#"<p class="box"><input id="confirm" name="confirm" type="checkbox" value="yes" required{checked}>
<label for="confirm">{label}</label></p>
"#
    )
}

/// The form, with what was written before and why it was not accepted.
fn show(form: View, lang: Lang, fields: &Fields, error: Option<Error>) -> Response {
    let t = lang.texts();
    let Section {
        title,
        about,
        button,
        ..
    } = (form.texts)(t);
    let action = link(form.path, lang);
    let inputs = (form.inputs)(lang, fields);
    let message = error.map_or(String::new(), |error| {
        let mut text = t.error(error).to_owned();
        if let Error::Waits(last_day) = error {
            text = until(&text, lang, last_day);
        }
        format!("<p class=\"error\" role=\"alert\">{text}</p>\n")
    });
    let mut body = format!(
        r#"<p>{about}</p>
<form method="post" action="{action}">
{message}{inputs}<button>{button}</button>
</form>
"#
    );
    if form.path == CREATE.path {
        let others = [PASSWORD, RECOVER, DELETE, KEEP].map(|other| {
            let (link, title) = (link(other.path, lang), (other.texts)(t).title);
            format!("<li><a href=\"{link}\">{title}</a></li>\n")
        });
        body += &format!("<h2>{}</h2>\n<ul>\n{}</ul>\n", t.more, others.concat());
    }
    let status = error.map_or(StatusCode::OK, Error::status);
    (status, layout(lang, Some(form.path), title, &body)).into_response()
}

/// Fills a text that says until when a deletion can be cancelled, and where.
fn until(text: &str, lang: Lang, last_day: Day) -> String {
    text.replace("{date}", &lang.texts().date(last_day))
        .replace("{keep}", &link(KEEP.path, lang))
}

/// What a form that worked has to show, besides its text.
enum Done {
    Nothing,
    /// The new recovery code.
    Code(Code),
    /// The last day to cancel the deletion.
    Until(Day),
}

impl From<Option<Code>> for Done {
    fn from(code: Option<Code>) -> Self { code.map_or(Self::Nothing, Self::Code) }
}

/// The page after a form that worked.
fn done(form: View, lang: Lang, result: &Done) -> Response {
    let t = lang.texts();
    let Section {
        done_title, done, ..
    } = (form.texts)(t);
    let mut body = format!("<p>{done}</p>\n");
    match result {
        Done::Nothing => {},
        Done::Code(code) => {
            let (title, code, about) = (t.new_code, &code.text, t.new_code_about);
            body += &format!(
                "<h2>{title}</h2>\n<p class=\"code\"><code>{code}</code></p>\n<p>{about}</p>\n"
            );
        },
        Done::Until(last_day) => body = until(&body, lang, *last_day),
    }
    layout(lang, None, done_title, &body).into_response()
}

/// The parts that all the pages share. `path` is where the same page is in the
/// other language. The pages after a form have none: the link would lose the
/// recovery code, which is shown only once.
fn layout(lang: Lang, path: Option<&str>, title: &str, body: &str) -> Html<String> {
    let t = lang.texts();
    let code = lang.code();
    let home = link("/", lang);
    let switch = path.map_or(String::new(), |path| {
        let other = lang.other();
        let (to, code, name) = (link(path, other), other.code(), other.texts().language);
        format!("<a href=\"{to}\" lang=\"{code}\" hreflang=\"{code}\">{name}</a>\n")
    });
    let (rules, rules_title) = (link("/rules", lang), t.rules_title);
    let (privacy, privacy_title) = (link("/privacy", lang), t.privacy_title);
    let (source, credit) = (t.source, t.credit);
    Html(format!(
        r#"<!DOCTYPE html>
<html lang="{code}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} - Ferrumland</title>
<link rel="stylesheet" href="/style.css">
</head>
<body>
<header>
<a href="{home}">Ferrumland</a>
{switch}</header>
<main>
<h1>{title}</h1>
{body}</main>
<footer>
<ul>
<li><a href="{rules}">{rules_title}</a></li>
<li><a href="{privacy}">{privacy_title}</a></li>
<li><a href="https://github.com/airvzxf/ferrumland">{source}</a></li>
</ul>
<p>{credit}</p>
</footer>
</body>
</html>
"#
    ))
}

fn link(path: &str, lang: Lang) -> String { format!("{path}?lang={}", lang.code()) }

/// Makes a text safe inside HTML, also between quotes. All that a person writes
/// goes through here.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn check_box(fields: &Fields) -> Result<(), Error> {
    if fields.confirm.is_empty() {
        return Err(Error::NotConfirmed);
    }
    Ok(())
}

/// Shows the result of a form.
fn answer(form: View, lang: Lang, fields: &Fields, result: Result<Done, Error>) -> Response {
    match result {
        Ok(result) => done(form, lang, &result),
        Err(error) => show(form, lang, fields, Some(error)),
    }
}

async fn create(
    State(service): App,
    lang: Lang,
    Caller(address): Caller,
    Form(fields): Form<Fields>,
) -> Response {
    let result = async {
        service.count_attempt(address)?;
        names::check_new(&fields.name, service.banned())?;
        names::check_new_password(&fields.name, &fields.new_password, &fields.again)?;
        check_box(&fields)?;
        let sent = fields.clone();
        service
            .give_code(move |service| {
                service
                    .create(address, &sent.name, &sent.new_password)
                    .map(Some)
            })
            .await
            .map(Done::from)
    };
    answer(CREATE, lang, &fields, result.await)
}

async fn password(
    State(service): App,
    lang: Lang,
    Caller(address): Caller,
    Form(fields): Form<Fields>,
) -> Response {
    let result = async {
        service.count_secret(address)?;
        names::check_new_password(&fields.name, &fields.new_password, &fields.again)?;
        let sent = fields.clone();
        service
            .work(move |service| {
                service.change_password(&sent.name, &sent.password, &sent.new_password)
            })
            .await
            .map(|()| Done::Nothing)
    };
    answer(PASSWORD, lang, &fields, result.await)
}

async fn recover(
    State(service): App,
    lang: Lang,
    Caller(address): Caller,
    Form(fields): Form<Fields>,
) -> Response {
    let result = async {
        service.count_secret(address)?;
        names::check_new_password(&fields.name, &fields.new_password, &fields.again)?;
        let sent = fields.clone();
        service
            .give_code(move |service| {
                service
                    .recover(&sent.name, &sent.code, &sent.new_password)
                    .map(Some)
            })
            .await
            .map(Done::from)
    };
    answer(RECOVER, lang, &fields, result.await)
}

async fn delete(
    State(service): App,
    lang: Lang,
    Caller(address): Caller,
    Form(fields): Form<Fields>,
) -> Response {
    let result = async {
        service.count_secret(address)?;
        check_box(&fields)?;
        let sent = fields.clone();
        service
            .work(move |service| service.delete(&sent.name, &sent.password))
            .await
            .map(Done::Until)
    };
    answer(DELETE, lang, &fields, result.await)
}

async fn keep(
    State(service): App,
    lang: Lang,
    Caller(address): Caller,
    Form(fields): Form<Fields>,
) -> Response {
    let result = async {
        service.count_secret(address)?;
        names::check_new_password(&fields.name, &fields.new_password, &fields.again)?;
        let sent = fields.clone();
        service
            .give_code(move |service| service.keep(&sent.name, &sent.password, &sent.new_password))
            .await
            .map(Done::from)
    };
    answer(KEEP, lang, &fields, result.await)
}

async fn rules(lang: Lang) -> Html<String> {
    let t = lang.texts();
    layout(lang, Some("/rules"), t.rules_title, t.rules)
}

async fn privacy(lang: Lang) -> Html<String> {
    let t = lang.texts();
    layout(lang, Some("/privacy"), t.privacy_title, t.privacy)
}

async fn style() -> impl IntoResponse {
    let headers = [
        (header::CONTENT_TYPE, "text/css; charset=utf-8"),
        (header::CACHE_CONTROL, "public, max-age=3600"),
    ];
    (headers, include_str!("style.css"))
}

async fn not_found(lang: Lang) -> Response {
    let t = lang.texts();
    let message = (t.not_found_title, t.not_found);
    (StatusCode::NOT_FOUND, notice(lang, message)).into_response()
}

/// For a form that another site sent.
pub fn refused(lang: Lang) -> Response {
    let t = lang.texts();
    let message = (t.refused_title, t.refused);
    (StatusCode::FORBIDDEN, notice(lang, message)).into_response()
}

fn notice(lang: Lang, (title, message): (&str, &str)) -> Html<String> {
    let (home, back) = (link("/", lang), lang.texts().back);
    let body = format!("<p>{message}</p>\n<p><a href=\"{home}\">{back}</a></p>\n");
    layout(lang, None, title, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_what_people_write() {
        assert_eq!(
            escape(r#"<b a="1" c='2'>&amp;"#),
            "&lt;b a=&quot;1&quot; c=&#39;2&#39;&gt;&amp;amp;"
        );
    }
}
