use axum::extract::{Path, State};
use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;

use crate::db::Database;
use crate::error::AppError;
use crate::models::{CreateEvaluationConfigRequest, CreateEvaluationRunRequest};

pub async fn create_config(
    State(db): State<Database>,
    Json(req): Json<CreateEvaluationConfigRequest>,
) -> Result<impl IntoResponse, AppError> {
    let config = db.create_evaluation_config(&req)?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(json!({ "data": config })),
    ))
}

pub async fn create_run(
    State(db): State<Database>,
    Json(req): Json<CreateEvaluationRunRequest>,
) -> Result<impl IntoResponse, AppError> {
    let run = db.create_evaluation_run(&req)?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(json!({ "data": run })),
    ))
}

pub async fn get_run(
    State(db): State<Database>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let run = db.get_run_with_results(&id)?;
    Ok(Json(json!({ "data": run })))
}

pub async fn get_run_results(
    State(db): State<Database>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let results = db.get_metric_results(&id)?;
    Ok(Json(json!({ "data": results })))
}
