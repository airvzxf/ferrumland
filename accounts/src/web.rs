//! The HTTP part: the protocol of the game, and what all the answers share.

use crate::{error::Error, limits::counted_address, names, page, service::Service, texts::Lang};
use auth_common::{
    SignInPayload, SignInResponse, UsernameLookupPayload, UsernameLookupResponse,
    UuidLookupPayload, UuidLookupResponse, ValidityCheckPayload, ValidityCheckResponse,
};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{ConnectInfo, DefaultBodyLimit, FromRequestParts, Request, State},
    http::{HeaderValue, Method, StatusCode, header, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::de::DeserializeOwned;
use std::{
    future::Future,
    io,
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::Duration,
};
use tokio::{net::TcpListener, sync::oneshot, time};
use tracing::info;

/// Enough for three passwords of 128 characters of 4 bytes, which take 12 when
/// they are encoded.
const MAX_BODY: usize = 8 * 1024;
const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; style-src 'self'; form-action 'self'; \
                                       base-uri 'none'; frame-ancestors 'none'";
/// How long the calls that are not finished can delay the end of the service.
const LAST_CALLS: Duration = Duration::from_secs(10);

pub type App = State<Arc<Service>>;

pub fn router(service: Arc<Service>) -> Router {
    Router::new()
        .route("/ping", get(async || "ok"))
        // The next three have no limit. The game server makes the calls of all its players
        // from one address: with a limit, anybody could use it up and lock everybody out.
        // Instead, the proxy closes them to everybody but the game server.
        .route("/verify", post(verify))
        .route("/uuid_to_username", post(uuid_to_username))
        .route("/username_to_uuid", post(username_to_uuid))
        .route("/generate_token", post(generate_token))
        .merge(page::router())
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(middleware::from_fn(guard))
        .with_state(service)
}

/// Answers calls until `stop` ends.
pub async fn serve(
    listener: TcpListener,
    service: Arc<Service>,
    stop: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    let cleaner = tokio::spawn({
        let service = service.clone();
        async move {
            let mut minutes = time::interval(Duration::from_secs(60));
            loop {
                minutes.tick().await;
                service.forget_old();
            }
        }
    });

    let (stopping, stopped) = oneshot::channel();
    let app = router(service).into_make_service_with_connect_info::<SocketAddr>();
    let server = axum::serve(listener, app).with_graceful_shutdown(async move {
        stop.await;
        info!("closing");
        let _ = stopping.send(());
    });
    let result = tokio::select! {
        result = server => result,
        // Somebody who never ends a request must not keep the service open.
        () = async { let _ = stopped.await; time::sleep(LAST_CALLS).await } => Ok(()),
    };
    cleaner.abort();
    result
}

/// Refuses what other sites send, and adds the headers of every answer.
async fn guard(lang: Lang, request: Request, next: Next) -> Response {
    // The browser writes this header, and a page cannot change it. The game does
    // not send it.
    let from_another_site = request
        .headers()
        .get("sec-fetch-site")
        .is_some_and(|site| site != "same-origin" && site != "none");
    let mut response = if request.method() == Method::POST && from_another_site {
        page::refused(lang)
    } else {
        next.run(request).await
    };

    let headers = response.headers_mut();
    for (name, value) in [
        (header::CONTENT_SECURITY_POLICY, CONTENT_SECURITY_POLICY),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    // Only the stylesheet has its own.
    headers
        .entry(header::CACHE_CONTROL)
        .or_insert(HeaderValue::from_static("no-store"));
    response
}

/// The address that the limits count.
pub struct Caller(pub IpAddr);

impl<S: Send + Sync> FromRequestParts<S> for Caller {
    type Rejection = <ConnectInfo<SocketAddr> as FromRequestParts<S>>::Rejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let ConnectInfo(peer) = ConnectInfo::<SocketAddr>::from_request_parts(parts, state).await?;
        // The last one, in case the proxy adds its header after one of the caller.
        let real_ip = parts.headers.get_all("x-real-ip").iter().next_back();
        let real_ip = real_ip.and_then(|address| address.to_str().ok());
        Ok(Self(counted_address(peer.ip(), real_ip)))
    }
}

/// The answer to the game when something fails: plain text, as in Veloren.
enum Failure {
    Service(Error),
    Json(serde_json::Error),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self { Self::Service(error) }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        match self {
            Self::Service(error) => (error.status(), error.to_string()),
            Self::Json(error) => (
                StatusCode::BAD_REQUEST,
                format!("Error decoding JSON: {error}"),
            ),
        }
        .into_response()
    }
}

/// `axum::Json` would ask for a `Content-Type`, which the game does not send.
fn parse<T: DeserializeOwned>(body: &Bytes) -> Result<T, Failure> {
    serde_json::from_slice(body).map_err(Failure::Json)
}

async fn generate_token(
    State(service): App,
    Caller(address): Caller,
    body: Bytes,
) -> Result<Json<SignInResponse>, Failure> {
    service.count_secret(address)?;
    let SignInPayload { username, password } = parse(&body)?;
    names::check_format(&username)?;
    let token = service
        .work(move |service| service.sign_in(&username, &password))
        .await?;
    Ok(Json(SignInResponse { token }))
}

async fn verify(State(service): App, body: Bytes) -> Result<Json<ValidityCheckResponse>, Failure> {
    let ValidityCheckPayload { token } = parse(&body)?;
    let uuid = service.verify(token)?;
    Ok(Json(ValidityCheckResponse { uuid }))
}

async fn uuid_to_username(
    State(service): App,
    body: Bytes,
) -> Result<Json<UsernameLookupResponse>, Failure> {
    let UsernameLookupPayload { uuid } = parse(&body)?;
    let username = service.name(uuid)?;
    Ok(Json(UsernameLookupResponse { username }))
}

async fn username_to_uuid(
    State(service): App,
    body: Bytes,
) -> Result<Json<UuidLookupResponse>, Failure> {
    let UuidLookupPayload { username } = parse(&body)?;
    let uuid = service.uuid(&username)?;
    Ok(Json(UuidLookupResponse { uuid }))
}
