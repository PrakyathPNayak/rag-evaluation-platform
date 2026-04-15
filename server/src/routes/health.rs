//! Health-check endpoint.

use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;

/// Returns `{"status":"ok"}` when the server is healthy.
pub async fn health_check() -> impl IntoResponse {
    Json(json!({ "status": "ok" }))
}
