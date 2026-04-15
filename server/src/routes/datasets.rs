use axum::extract::{Path, State};
use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;

use crate::db::Database;
use crate::error::AppError;
use crate::models::CreateDatasetRequest;

pub async fn create_dataset(
    State(db): State<Database>,
    Json(req): Json<CreateDatasetRequest>,
) -> Result<impl IntoResponse, AppError> {
    let dataset = db.create_dataset(&req)?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(json!({ "data": dataset })),
    ))
}

pub async fn list_datasets(State(db): State<Database>) -> Result<impl IntoResponse, AppError> {
    let datasets = db.list_datasets()?;
    Ok(Json(json!({ "data": datasets })))
}

pub async fn get_dataset(
    State(db): State<Database>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let dataset = db.get_dataset(&id)?;
    Ok(Json(json!({ "data": dataset })))
}
