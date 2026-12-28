use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Json,
    extract::{Path as RoutePath, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use reqwest::{Client, Url};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

const GOOGLE_ISSUER: &str = "https://accounts.google.com";
const GOOGLE_AUTHORIZE: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_TOKEN: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_KEYS: &str = "https://www.googleapis.com/oauth2/v3/certs";
const CALLBACK_PATH: &str = "v1/auth/google/callback";

pub(crate) struct Service {
    pub database: Mutex<Connection>,
    pub dataset: openboard_core::sync::Dataset,
    pub http: Client,
    pub origin: Url,
    pub owner: Owner,
    pub credentials: GoogleClient,
}

pub(crate) enum Owner {
    Subject(String),
    LocalEnrollment(String),
}

impl Owner {
    pub(crate) fn configuration(&self) -> &str {
        match self {
            Self::Subject(value) | Self::LocalEnrollment(value) => value,
        }
    }

    fn scope(&self) -> &'static str {
        match self {
            Self::Subject(_) => "openid",
            Self::LocalEnrollment(_) => "openid email",
        }
    }

    fn allows(&self, db: &Connection, claims: &Claims) -> rusqlite::Result<bool> {
        match self {
            Self::Subject(subject) => Ok(subject == &claims.sub),
            Self::LocalEnrollment(email) => {
                let bound: Option<String> = db
                    .query_row("SELECT google_subject FROM local_enrollment WHERE singleton=1", [], |row| row.get(0))
                    .optional()?;
                if let Some(bound) = bound {
                    return Ok(bound == claims.sub);
                }
                if claims.email_verified && claims.email.as_deref() == Some(email) && valid_subject(&claims.sub) {
                    db.execute(
                        "INSERT INTO local_enrollment (singleton, google_subject) VALUES (1, ?1)",
                        [&claims.sub],
                    )?;
                    return Ok(true);
                }
                Ok(false)
            }
        }
    }
}

pub(crate) fn valid_subject(subject: &str) -> bool {
    !subject.is_empty() && subject.len() <= 255 && subject.bytes().all(|byte| byte.is_ascii_digit())
}

#[derive(Deserialize)]
pub(crate) struct GoogleClient {
    client_id: String,
    client_secret: String,
    redirect_uris: Vec<String>,
}

impl GoogleClient {
    pub(crate) fn read(path: &Path, origin: &Url) -> Result<Self, Box<dyn std::error::Error>> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if path.metadata()?.permissions().mode() & 0o077 != 0 {
                return Err("Google client file must be accessible only to its owner (chmod 600).".into());
            }
        }
        #[derive(Deserialize)]
        struct Download {
            web: GoogleClient,
        }
        let config: Download = serde_json::from_reader(std::fs::File::open(path)?)?;
        if config.web.client_id.is_empty()
            || config.web.client_secret.is_empty()
            || !config.web.redirect_uris.iter().any(|uri| uri == origin.join(CALLBACK_PATH).unwrap().as_str())
        {
            return Err("Configure a Google web client for this server's exact callback URL.".into());
        }
        Ok(config.web)
    }
}

pub(crate) fn private_file(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let file = std::fs::OpenOptions::new().create(true).write(true).truncate(false).mode(0o600).open(path)?;
        if file.metadata()?.permissions().mode() & 0o077 != 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "Sync store must have mode 600."));
        }
    }
    Ok(())
}

pub(crate) fn open_database(path: &Path, owner: &str) -> Result<Connection, Box<dyn std::error::Error>> {
    private_file(path)?;
    let db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(5))?;
    db.execute_batch(
        "PRAGMA journal_mode = WAL;
         CREATE TABLE IF NOT EXISTS owner_identity (
             singleton INTEGER PRIMARY KEY CHECK (singleton=1),
             google_subject TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS local_enrollment (
             singleton INTEGER PRIMARY KEY CHECK (singleton=1),
             google_subject TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS sign_in_attempt (
             id TEXT PRIMARY KEY,
             start_digest TEXT UNIQUE,
             verifier_digest TEXT NOT NULL,
             state_digest TEXT UNIQUE,
             nonce TEXT,
             google_verifier TEXT,
             device_name TEXT NOT NULL,
             expires_at INTEGER NOT NULL,
             phase TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS device (
             id TEXT PRIMARY KEY,
             name TEXT NOT NULL,
             created_at INTEGER NOT NULL,
             last_seen_at INTEGER NOT NULL,
             access_digest TEXT UNIQUE,
             access_expires_at INTEGER NOT NULL,
             refresh_digest TEXT UNIQUE,
             refresh_expires_at INTEGER NOT NULL,
             revoked_at INTEGER
         );",
    )?;
    db.execute("INSERT OR IGNORE INTO owner_identity (singleton, google_subject) VALUES (1, ?1)", [owner])?;
    let bound_owner: String =
        db.query_row("SELECT google_subject FROM owner_identity WHERE singleton=1", [], |row| row.get(0))?;
    if owner != bound_owner {
        return Err("The sync database belongs to a different Google account.".into());
    }
    Ok(db)
}

/// Opaque secrets need no embedded identity. Two independently generated v4 UUIDs provide
/// 244 random bits, before encoding. Only SHA-256 digests are kept for bearer credentials.
pub(crate) fn secret() -> String {
    let mut bytes = [0u8; 32];
    bytes[..16].copy_from_slice(Uuid::new_v4().as_bytes());
    bytes[16..].copy_from_slice(Uuid::new_v4().as_bytes());
    URL_SAFE_NO_PAD.encode(bytes)
}

fn digest(value: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(value.as_bytes()))
}

fn wire_secret(value: &str) -> bool {
    value.len() == 43 && URL_SAFE_NO_PAD.decode(value).is_ok_and(|decoded| decoded.len() == 32)
}

pub(crate) struct ApiError(pub StatusCode, pub &'static str, pub &'static str);

impl From<rusqlite::Error> for ApiError {
    fn from(_: rusqlite::Error) -> Self {
        Self(StatusCode::INTERNAL_SERVER_ERROR, "storage_error", "OpenBoard could not save your request.")
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.0,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({
                "error": {"code": self.1, "message": self.2}
            })),
        )
            .into_response()
    }
}

fn invalid_attempt() -> ApiError {
    ApiError(StatusCode::UNAUTHORIZED, "sign_in_invalid", "Start a new sign-in from OpenBoard.")
}

fn invalid_device() -> ApiError {
    ApiError(StatusCode::UNAUTHORIZED, "device_invalid", "Device access has ended.")
}

pub(crate) fn response<T: Serialize>(value: T) -> impl IntoResponse {
    ([(header::CACHE_CONTROL, "no-store")], Json(value))
}

type App = State<Arc<Service>>;

#[derive(Deserialize)]
pub(crate) struct Attempt {
    verifier_digest: String,
    device_name: String,
}

pub(crate) async fn attempt(State(service): App, Json(input): Json<Attempt>) -> Result<impl IntoResponse, ApiError> {
    let device_name = input.device_name.trim();
    if !wire_secret(&input.verifier_digest)
        || device_name.chars().count() > 64
        || device_name.chars().any(char::is_control)
    {
        return Err(ApiError(StatusCode::BAD_REQUEST, "invalid_input", "Check the device name and try again."));
    }
    let mut db = service.database.lock().unwrap();
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute("DELETE FROM sign_in_attempt WHERE expires_at <= unixepoch()", [])?;
    let count: i64 = tx.query_row("SELECT count(*) FROM sign_in_attempt", [], |row| row.get(0))?;
    if count >= 24 {
        return Err(ApiError(StatusCode::TOO_MANY_REQUESTS, "sign_in_busy", "Wait before starting another sign-in."));
    }
    let id = secret();
    let start = secret();
    let mut url = service.origin.join("v1/auth/google/start").unwrap();
    url.query_pairs_mut().append_pair("ticket", &start);
    tx.execute(
        "INSERT INTO sign_in_attempt (id, start_digest, verifier_digest, device_name, expires_at, phase)
         VALUES (?1, ?2, ?3, ?4, unixepoch() + 300, 'new')",
        params![
            id,
            digest(&start),
            input.verifier_digest,
            if device_name.is_empty() { "OpenBoard device" } else { device_name }
        ],
    )?;
    tx.commit()?;
    Ok(response(json!({"attempt_id":id, "browser_url":url.as_str(), "expires_in":300})))
}

#[derive(Deserialize)]
pub(crate) struct BrowserStart {
    ticket: String,
}

pub(crate) async fn start(
    State(service): App,
    Query(input): Query<BrowserStart>,
) -> Result<impl IntoResponse, ApiError> {
    if !wire_secret(&input.ticket) {
        return Err(invalid_attempt());
    }
    let state = secret();
    let nonce = secret();
    let verifier = secret();
    let db = service.database.lock().unwrap();
    let changed = db.execute(
        "UPDATE sign_in_attempt SET start_digest=NULL, state_digest=?2, nonce=?3, google_verifier=?4, phase='browser'
         WHERE start_digest=?1 AND phase='new' AND expires_at > unixepoch()",
        params![digest(&input.ticket), digest(&state), nonce, verifier],
    )?;
    if changed != 1 {
        return Err(invalid_attempt());
    }
    let mut url = Url::parse(GOOGLE_AUTHORIZE).unwrap();
    url.query_pairs_mut()
        .append_pair("client_id", &service.credentials.client_id)
        .append_pair("redirect_uri", service.origin.join(CALLBACK_PATH).unwrap().as_str())
        .append_pair("response_type", "code")
        .append_pair("scope", service.owner.scope())
        .append_pair("state", &state)
        .append_pair("nonce", &nonce)
        .append_pair("code_challenge", &digest(&verifier))
        .append_pair("code_challenge_method", "S256")
        .append_pair("prompt", "select_account");
    Ok(([(header::CACHE_CONTROL, "no-store"), (header::REFERRER_POLICY, "no-referrer")], Redirect::to(url.as_str())))
}

#[derive(Deserialize)]
pub(crate) struct Callback {
    state: String,
    code: Option<String>,
}

#[derive(Deserialize)]
struct IdToken {
    id_token: String,
}

#[derive(Deserialize)]
struct Claims {
    sub: String,
    nonce: String,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
}

async fn verify_google(service: &Service, code: &str, nonce: &str, verifier: &str) -> Option<Claims> {
    let redirect = service.origin.join(CALLBACK_PATH).ok()?;
    let token: IdToken = service
        .http
        .post(GOOGLE_TOKEN)
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("client_id", service.credentials.client_id.as_str()),
            ("client_secret", service.credentials.client_secret.as_str()),
            ("redirect_uri", redirect.as_str()),
            ("code_verifier", verifier),
        ])
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    let key_id = decode_header(&token.id_token).ok()?.kid?;
    let keys: JwkSet = service.http.get(GOOGLE_KEYS).send().await.ok()?.error_for_status().ok()?.json().await.ok()?;
    let key = DecodingKey::from_jwk(keys.find(&key_id)?).ok()?;
    let mut checks = Validation::new(Algorithm::RS256);
    checks.set_issuer(&[GOOGLE_ISSUER, "accounts.google.com"]);
    checks.set_audience(&[&service.credentials.client_id]);
    checks.set_required_spec_claims(&["iss", "aud", "exp", "sub", "iat"]);
    let token = decode::<Claims>(&token.id_token, &key, &checks).ok()?;
    (token.claims.nonce == nonce).then_some(token.claims)
}

pub(crate) async fn callback(
    State(service): App,
    Query(input): Query<Callback>,
) -> Result<impl IntoResponse, ApiError> {
    if !wire_secret(&input.state) {
        return Err(invalid_attempt());
    }
    let (id, nonce, verifier): (String, String, String) = {
        let db = service.database.lock().unwrap();
        db.query_row(
            "UPDATE sign_in_attempt SET state_digest=NULL, phase='checking'
             WHERE state_digest=?1 AND phase='browser' AND expires_at > unixepoch()
             RETURNING id, nonce, google_verifier",
            [digest(&input.state)],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?
        .ok_or_else(invalid_attempt)?
    };
    let claims = match input.code {
        Some(code) if !code.is_empty() && code.len() <= 2048 => verify_google(&service, &code, &nonce, &verifier).await,
        _ => None,
    };
    let mut db = service.database.lock().unwrap();
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let active: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM sign_in_attempt WHERE id=?1 AND phase='checking' AND expires_at > unixepoch())",
        [&id],
        |row| row.get(0),
    )?;
    let approved = match claims {
        Some(claims) if active => service.owner.allows(&tx, &claims)?,
        _ => false,
    };
    let changed = tx.execute(
        "UPDATE sign_in_attempt SET phase=?2, nonce=NULL, google_verifier=NULL
         WHERE id=?1 AND phase='checking' AND expires_at > unixepoch()",
        params![id, if approved { "approved" } else { "denied" }],
    )?;
    tx.commit()?;
    let result = if approved && changed == 1 {
        "<!doctype html><title>OpenBoard</title><p>Sign-in finished. Return to OpenBoard.</p>"
    } else {
        "<!doctype html><title>OpenBoard</title><p>OpenBoard could not confirm access. Return to OpenBoard and try again.</p>"
    };
    Ok(([(header::CACHE_CONTROL, "no-store"), (header::REFERRER_POLICY, "no-referrer")], Html(result)))
}

#[derive(Deserialize)]
pub(crate) struct Finish {
    attempt_id: String,
    verifier: String,
}

#[derive(Serialize)]
struct Credentials {
    device_id: String,
    access_token: String,
    refresh_token: String,
    expires_in: i64,
}

fn credentials(device_id: String) -> Credentials {
    Credentials { device_id, access_token: secret(), refresh_token: secret(), expires_in: 900 }
}

pub(crate) async fn finish(State(service): App, Json(input): Json<Finish>) -> Result<impl IntoResponse, ApiError> {
    if !wire_secret(&input.attempt_id) || !wire_secret(&input.verifier) {
        return Err(invalid_attempt());
    }
    let mut db = service.database.lock().unwrap();
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (phase, name): (String, String) = tx.query_row(
        "SELECT phase, device_name FROM sign_in_attempt WHERE id=?1 AND verifier_digest=?2 AND expires_at > unixepoch()",
        params![input.attempt_id, digest(&input.verifier)], |row| Ok((row.get(0)?, row.get(1)?)),
    ).optional()?.ok_or_else(invalid_attempt)?;
    match phase.as_str() {
        "new" | "browser" | "checking" => Ok(response(json!({"status":"pending", "retry_after":2}))),
        "approved" => {
            let tokens = credentials(Uuid::new_v4().to_string());
            tx.execute(
                "INSERT INTO device (id, name, created_at, last_seen_at, access_digest, access_expires_at, refresh_digest, refresh_expires_at)
                 VALUES (?1, ?2, unixepoch(), unixepoch(), ?3, unixepoch() + ?4, ?5, unixepoch() + 2592000)",
                params![tokens.device_id, name, digest(&tokens.access_token), tokens.expires_in, digest(&tokens.refresh_token)],
            )?;
            tx.execute("UPDATE sign_in_attempt SET phase='finished' WHERE id=?1", [input.attempt_id])?;
            tx.commit()?;
            Ok(response(json!({"status":"complete", "credentials":tokens})))
        }
        _ => Err(invalid_attempt()),
    }
}

#[derive(Deserialize)]
pub(crate) struct Refresh {
    refresh_token: String,
}

pub(crate) async fn refresh(State(service): App, Json(input): Json<Refresh>) -> Result<impl IntoResponse, ApiError> {
    if !wire_secret(&input.refresh_token) {
        return Err(invalid_device());
    }
    let access_token = secret();
    let refresh_token = secret();
    let db = service.database.lock().unwrap();
    let device_id = db
        .query_row(
            "UPDATE device SET last_seen_at=unixepoch(), access_digest=?2, access_expires_at=unixepoch()+900,
             refresh_digest=?3, refresh_expires_at=unixepoch()+2592000
         WHERE refresh_digest=?1 AND refresh_expires_at > unixepoch() AND revoked_at IS NULL RETURNING id",
            params![digest(&input.refresh_token), digest(&access_token), digest(&refresh_token)],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(invalid_device)?;
    Ok(response(Credentials { device_id, access_token, refresh_token, expires_in: 900 }))
}

pub(crate) fn device(db: &Connection, headers: &HeaderMap) -> Result<String, ApiError> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .filter(|token| wire_secret(token))
        .ok_or_else(invalid_device)?;
    db.query_row(
        "SELECT id FROM device WHERE access_digest=?1 AND access_expires_at > unixepoch() AND revoked_at IS NULL",
        [digest(token)],
        |row| row.get(0),
    )
    .optional()?
    .ok_or_else(invalid_device)
}

fn revoke_device(db: &Connection, id: &str) -> Result<(), ApiError> {
    let affected = db.execute(
        "UPDATE device SET revoked_at=unixepoch(), access_digest=NULL, refresh_digest=NULL WHERE id=?1 AND revoked_at IS NULL", [id],
    )?;
    if affected == 0 {
        return Err(ApiError(StatusCode::NOT_FOUND, "device_not_found", "This device is no longer connected."));
    }
    Ok(())
}

pub(crate) async fn sign_out(State(service): App, headers: HeaderMap) -> Result<StatusCode, ApiError> {
    let mut db = service.database.lock().unwrap();
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    revoke_device(&tx, &device(&tx, &headers)?)?;
    tx.commit()?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn revoke(
    State(service): App,
    headers: HeaderMap,
    RoutePath(id): RoutePath<String>,
) -> Result<StatusCode, ApiError> {
    let mut db = service.database.lock().unwrap();
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    device(&tx, &headers)?;
    revoke_device(&tx, &id)?;
    tx.commit()?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn devices(State(service): App, headers: HeaderMap) -> Result<impl IntoResponse, ApiError> {
    let db = service.database.lock().unwrap();
    let own_id = device(&db, &headers)?;
    let mut query =
        db.prepare("SELECT id, name, last_seen_at FROM device WHERE revoked_at IS NULL ORDER BY created_at, id")?;
    let rows = query.query_map([], |row| {
        let id: String = row.get(0)?;
        Ok(json!({"id":id, "name":row.get::<_, String>(1)?, "last_seen_at":row.get::<_, i64>(2)?, "current":id == own_id}))
    })?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(response(json!({"devices":rows})))
}
