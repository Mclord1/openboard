//! Private OpenBoard sync service. The production listener belongs behind an HTTPS reverse proxy.

mod auth;
mod tasks;

use std::{env, net::SocketAddr, path::Path, sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    routing::{get, post},
};
use openboard_core::sync::Dataset;
use reqwest::{Client, Url, redirect::Policy};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    if let Some(command) = args.next() {
        if command != "checkpoint" {
            return Err("Usage: openboard-sync [checkpoint TASK_DATABASE]".into());
        }
        let path = args.next().ok_or("Give the existing task database for checkpoint export.")?;
        if args.next().is_some() || !Path::new(&path).is_file() {
            return Err("Checkpoint requires exactly one existing task database.".into());
        }
        let dataset = Dataset::open(path)?;
        println!("{}", serde_json::to_string_pretty(&dataset.recovery_checkpoint()?)?);
        return Ok(());
    }
    let listener: SocketAddr = env::var("OPENBOARD_SYNC_BIND").unwrap_or_else(|_| "127.0.0.1:48861".into()).parse()?;
    if !listener.ip().is_loopback() {
        return Err("The sync service must listen on loopback behind an HTTPS reverse proxy.".into());
    }
    let origin = Url::parse(&env::var("OPENBOARD_SYNC_ORIGIN")?)?;
    let local = origin.scheme() == "http" && matches!(origin.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
    if (!local && origin.scheme() != "https")
        || origin.host().is_none()
        || origin.path() != "/"
        || origin.query().is_some()
        || origin.fragment().is_some()
        || !origin.username().is_empty()
        || origin.password().is_some()
    {
        return Err(
            "Set OPENBOARD_SYNC_ORIGIN to the HTTPS origin (HTTP loopback is allowed for local testing).".into()
        );
    }
    let owner = match env::var("OPENBOARD_GOOGLE_OWNER_SUB") {
        Ok(subject) if auth::valid_subject(&subject) => auth::Owner::Subject(subject),
        Err(env::VarError::NotPresent) if local => {
            let email = env::var("OPENBOARD_GOOGLE_LOCAL_OWNER_EMAIL")?;
            if email.trim() != email || !email.contains('@') {
                return Err("Set the exact Google account email to enroll on loopback.".into());
            }
            auth::Owner::LocalEnrollment(email)
        }
        _ => return Err("Set OPENBOARD_GOOGLE_OWNER_SUB to the pre-enrolled owner's Google account ID.".into()),
    };
    let credentials_path = env::var("OPENBOARD_GOOGLE_CLIENT_FILE")?;
    let credentials = auth::GoogleClient::read(Path::new(&credentials_path), &origin)?;
    let db_path = env::var("OPENBOARD_SYNC_DB")?;
    let database = auth::open_database(Path::new(&db_path), owner.configuration())?;
    // Keep the task store under the same private directory as the authorization database.
    let task_path = Path::new(&db_path).with_extension("tasks.sqlite");
    auth::private_file(&task_path)?;
    let dataset = Dataset::open(task_path.to_str().ok_or("The store path must be UTF-8.")?.into())?;
    if let Ok(path) = env::var("OPENBOARD_SYNC_RECOVERY_MANIFEST") {
        let manifest = serde_json::from_reader(std::fs::File::open(path)?)?;
        // Revoke sessions before opening the listener. If recovery fails, fail closed.
        database.execute(
            "UPDATE device SET revoked_at=unixepoch(), access_digest=NULL, refresh_digest=NULL WHERE revoked_at IS NULL", [],
        )?;
        database.execute("DELETE FROM sign_in_attempt", [])?;
        dataset.recover_generation(manifest)?;
        eprintln!(
            "Restored OpenBoard dataset has a new generation. Remove the one-use recovery manifest setting before the next start."
        );
    }
    let state = Arc::new(auth::Service {
        database: database.into(),
        dataset,
        http: Client::builder().timeout(Duration::from_secs(10)).redirect(Policy::none()).build()?,
        origin,
        owner,
        credentials,
    });
    let router = Router::new()
        .route("/health", get(|| async { Json(json!({"status":"ok"})) }))
        .route("/v1/auth/attempts", post(auth::attempt))
        .route("/v1/auth/google/start", get(auth::start))
        .route("/v1/auth/google/callback", get(auth::callback))
        .route("/v1/auth/finish", post(auth::finish))
        .route("/v1/auth/refresh", post(auth::refresh))
        .route("/v1/auth/sign-out", post(auth::sign_out))
        .route("/v1/devices", get(auth::devices))
        .route("/v1/devices/{id}/revoke", post(auth::revoke))
        .route("/v1/sync/status", get(tasks::status))
        .route("/v1/sync/bootstrap", post(tasks::seed).layer(DefaultBodyLimit::max(4 * 1024 * 1024)))
        .route("/v1/sync/snapshot", get(tasks::snapshot))
        .route("/v1/sync/push", post(tasks::push).layer(DefaultBodyLimit::max(16 * 1024 * 1024)))
        .route("/v1/sync/pull", get(tasks::pull))
        .layer(DefaultBodyLimit::max(16 * 1024))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(listener).await?;
    eprintln!("OpenBoard authentication service listening on {}", listener.local_addr()?);
    axum::serve(listener, router).await?;
    Ok(())
}
