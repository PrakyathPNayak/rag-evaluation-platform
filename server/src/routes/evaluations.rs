//! HTTP route handlers for evaluation configs, runs, and execution.

use axum::extract::{Path, State};
use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;

use crate::db::Database;
use crate::error::AppError;
use crate::evaluator::Evaluator;
use crate::models::{CreateEvaluationConfigRequest, CreateEvaluationRunRequest};

/// Create a new evaluation configuration.
pub async fn create_config(
    State(db): State<Database>,
    Json(req): Json<CreateEvaluationConfigRequest>,
) -> Result<impl IntoResponse, AppError> {
    req.validate()?;
    let config = db.create_evaluation_config(&req)?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(json!({ "data": config })),
    ))
}

/// Create a new evaluation run (pending status).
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

/// Execute an evaluation run: chunks documents, embeds, retrieves, computes metrics.
pub async fn execute_run(
    State(db): State<Database>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let evaluator = Evaluator::new(db.clone());
    evaluator.execute(&id)?;
    let run = db.get_run_with_results(&id)?;
    Ok(Json(json!({ "data": run })))
}

/// Get a run with its metric results.
pub async fn get_run(
    State(db): State<Database>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let run = db.get_run_with_results(&id)?;
    Ok(Json(json!({ "data": run })))
}

/// Get metric results for a run.
pub async fn get_run_results(
    State(db): State<Database>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let results = db.get_metric_results(&id)?;
    Ok(Json(json!({ "data": results })))
}
