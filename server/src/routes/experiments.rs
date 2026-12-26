//! HTTP route handlers for experiment management.

use axum::extract::{Path, State};
use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;

use crate::db::Database;
use crate::error::AppError;
use crate::models::CreateExperimentRequest;

/// Create a new experiment.
pub async fn create_experiment(
    State(db): State<Database>,
    Json(req): Json<CreateExperimentRequest>,
) -> Result<impl IntoResponse, AppError> {
    req.validate()?;
    let experiment = tokio::task::spawn_blocking(move || db.create_experiment(&req))
        .await
        .map_err(|e| AppError::Internal(format!("blocking task failed: {e}")))??;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(json!({ "data": experiment })),
    ))
}

/// List all experiments.
pub async fn list_experiments(State(db): State<Database>) -> Result<impl IntoResponse, AppError> {
    let experiments = tokio::task::spawn_blocking(move || db.list_experiments())
        .await
        .map_err(|e| AppError::Internal(format!("blocking task failed: {e}")))??;
    Ok(Json(json!({ "data": experiments })))
}

/// Get an experiment with its evaluation configs.
pub async fn get_experiment(
    State(db): State<Database>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let exp = tokio::task::spawn_blocking(move || db.get_experiment_with_configs(&id))
        .await
        .map_err(|e| AppError::Internal(format!("blocking task failed: {e}")))??;
    Ok(Json(json!({ "data": exp })))
}
