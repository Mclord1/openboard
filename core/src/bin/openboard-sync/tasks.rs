use std::sync::Arc;

use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use openboard_core::{
    CoreError,
    sync::{Mutation, Seed},
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::auth::{self, ApiError, Service};

type App = State<Arc<Service>>;

fn domain_error(error: CoreError) -> ApiError {
    match error {
        CoreError::InvalidInput { .. } | CoreError::Import { .. } => {
            ApiError(StatusCode::UNPROCESSABLE_ENTITY, "invalid_sync_action", "Check the task action or seed.")
        }
        CoreError::NotFound { .. } => ApiError(
            StatusCode::CONFLICT,
            "sync_dependency_missing",
            "The action needs a record that is no longer available.",
        ),
        _ => ApiError(StatusCode::INTERNAL_SERVER_ERROR, "storage_error", "OpenBoard could not save your request."),
    }
}

fn generation_changed() -> ApiError {
    ApiError(StatusCode::CONFLICT, "generation_changed", "Review and restore sync.")
}

pub(crate) async fn status(State(service): App, headers: HeaderMap) -> Result<impl IntoResponse, ApiError> {
    let db = service.database.lock().unwrap();
    auth::device(&db, &headers)?;
    let generation = service.dataset.generation().map_err(domain_error)?;
    Ok(auth::response(json!({
        "generation": generation,
        "capabilities": ["prototype_task_create", "prototype_task_fields", "task_move", "task_delete", "project", "whiteboard", "generation_recovery", "workspace_configuration", "workspace_import"],
        "full_sync": false
    })))
}

pub(crate) async fn seed(
    State(service): App,
    headers: HeaderMap,
    Json(input): Json<Seed>,
) -> Result<impl IntoResponse, ApiError> {
    let db = service.database.lock().unwrap();
    auth::device(&db, &headers)?;
    let generation = service.dataset.seed(input).map_err(domain_error)?;
    Ok(auth::response(json!({"generation":generation})))
}

pub(crate) async fn snapshot(State(service): App, headers: HeaderMap) -> Result<impl IntoResponse, ApiError> {
    let db = service.database.lock().unwrap();
    auth::device(&db, &headers)?;
    Ok(auth::response(service.dataset.snapshot().map_err(domain_error)?))
}

pub(crate) async fn push(
    State(service): App,
    headers: HeaderMap,
    Json(input): Json<Mutation>,
) -> Result<impl IntoResponse, ApiError> {
    // Hold admission through the write, so a concurrent revoke cannot overtake an accepted write.
    let db = service.database.lock().unwrap();
    auth::device(&db, &headers)?;
    let result = service.dataset.push(input).map_err(domain_error)?.ok_or_else(generation_changed)?;
    Ok(auth::response(result))
}

#[derive(Deserialize)]
pub(crate) struct Pull {
    generation: Uuid,
    after: i64,
}

pub(crate) async fn pull(
    State(service): App,
    headers: HeaderMap,
    Query(input): Query<Pull>,
) -> Result<impl IntoResponse, ApiError> {
    let db = service.database.lock().unwrap();
    auth::device(&db, &headers)?;
    let changes =
        service.dataset.pull(input.generation, input.after).map_err(domain_error)?.ok_or_else(generation_changed)?;
    Ok(auth::response(changes))
}
