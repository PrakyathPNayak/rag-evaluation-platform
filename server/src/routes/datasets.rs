//! HTTP route handlers for dataset management.

use axum::extract::{Path, State};
use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;

use crate::db::Database;
use crate::error::AppError;
use crate::models::{AddDocumentsRequest, AddQueriesRequest, CreateDatasetRequest};

/// Create a new dataset.
pub async fn create_dataset(
    State(db): State<Database>,
    Json(req): Json<CreateDatasetRequest>,
) -> Result<impl IntoResponse, AppError> {
    req.validate()?;
    let dataset = tokio::task::spawn_blocking(move || db.create_dataset(&req))
        .await
        .map_err(|e| AppError::Internal(format!("blocking task failed: {e}")))??;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(json!({ "data": dataset })),
    ))
}

/// List all datasets.
pub async fn list_datasets(State(db): State<Database>) -> Result<impl IntoResponse, AppError> {
    let datasets = tokio::task::spawn_blocking(move || db.list_datasets())
        .await
        .map_err(|e| AppError::Internal(format!("blocking task failed: {e}")))??;
    Ok(Json(json!({ "data": datasets })))
}

/// Get a dataset by ID.
pub async fn get_dataset(
    State(db): State<Database>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let dataset = tokio::task::spawn_blocking(move || db.get_dataset(&id))
        .await
        .map_err(|e| AppError::Internal(format!("blocking task failed: {e}")))??;
    Ok(Json(json!({ "data": dataset })))
}

/// Add documents to a dataset.
pub async fn add_documents(
    State(db): State<Database>,
    Path(id): Path<String>,
    Json(req): Json<AddDocumentsRequest>,
) -> Result<impl IntoResponse, AppError> {
    req.validate()?;
    let docs = tokio::task::spawn_blocking(move || {
        // Verify dataset exists
        db.get_dataset(&id)?;
        db.add_documents(&id, &req.documents)
    })
    .await
    .map_err(|e| AppError::Internal(format!("blocking task failed: {e}")))??;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(json!({ "data": docs })),
    ))
}

/// Add queries with relevance judgments to a dataset.
pub async fn add_queries(
    State(db): State<Database>,
    Path(id): Path<String>,
    Json(req): Json<AddQueriesRequest>,
) -> Result<impl IntoResponse, AppError> {
    req.validate()?;
    let queries = tokio::task::spawn_blocking(move || {
        // Verify dataset exists
        db.get_dataset(&id)?;
        db.add_queries(&id, &req.queries)
    })
    .await
    .map_err(|e| AppError::Internal(format!("blocking task failed: {e}")))??;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(json!({ "data": queries })),
    ))
}
