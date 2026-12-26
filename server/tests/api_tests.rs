//! Integration tests for the RAG evaluation platform HTTP API.

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::routing::{get, post};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

fn test_app() -> Router {
    let db = rageval_server::db::Database::in_memory().unwrap();

    Router::new()
        .route("/health", get(rageval_server::routes::health::health_check))
        .route(
            "/api/datasets",
            post(rageval_server::routes::datasets::create_dataset)
                .get(rageval_server::routes::datasets::list_datasets),
        )
        .route(
            "/api/datasets/:id",
            get(rageval_server::routes::datasets::get_dataset),
        )
        .route(
            "/api/datasets/:id/documents",
            post(rageval_server::routes::datasets::add_documents),
        )
        .route(
            "/api/datasets/:id/queries",
            post(rageval_server::routes::datasets::add_queries),
        )
        .route(
            "/api/experiments",
            post(rageval_server::routes::experiments::create_experiment)
                .get(rageval_server::routes::experiments::list_experiments),
        )
        .route(
            "/api/experiments/:id",
            get(rageval_server::routes::experiments::get_experiment),
        )
        .route(
            "/api/evaluations/configs",
            post(rageval_server::routes::evaluations::create_config),
        )
        .route(
            "/api/evaluations/runs",
            post(rageval_server::routes::evaluations::create_run),
        )
        .route(
            "/api/evaluations/runs/:id",
            get(rageval_server::routes::evaluations::get_run),
        )
        .route(
            "/api/evaluations/runs/:id/execute",
            post(rageval_server::routes::evaluations::execute_run),
        )
        .route(
            "/api/evaluations/runs/:id/results",
            get(rageval_server::routes::evaluations::get_run_results),
        )
        .with_state(db)
}

async fn json_request(app: &Router, method: Method, uri: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap();

    let response = app.clone().oneshot(req).await.unwrap();
    let status = response.status();
    let body_bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body_bytes).unwrap();
    (status, json)
}

async fn get_request(app: &Router, uri: &str) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(Method::GET)
        .uri(uri)
        .body(Body::empty())
        .unwrap();

    let response = app.clone().oneshot(req).await.unwrap();
    let status = response.status();
    let body_bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body_bytes).unwrap();
    (status, json)
}

#[tokio::test]
async fn test_health_check() {
    let app = test_app();
    let (status, body) = get_request(&app, "/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn test_experiment_crud() {
    let app = test_app();

    // Create
    let (status, body) = json_request(
        &app,
        Method::POST,
        "/api/experiments",
        json!({"name": "test exp", "description": "a test"}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let exp_id = body["data"]["id"].as_str().unwrap().to_string();

    // List
    let (status, body) = get_request(&app, "/api/experiments").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"].as_array().unwrap().len(), 1);

    // Get
    let (status, body) = get_request(&app, &format!("/api/experiments/{exp_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["name"], "test exp");
}

#[tokio::test]
async fn test_dataset_crud() {
    let app = test_app();

    let (status, body) =
        json_request(&app, Method::POST, "/api/datasets", json!({"name": "ds1"})).await;
    assert_eq!(status, StatusCode::CREATED);
    let ds_id = body["data"]["id"].as_str().unwrap().to_string();

    let (status, body) = get_request(&app, &format!("/api/datasets/{ds_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["name"], "ds1");
}

#[tokio::test]
async fn test_not_found() {
    let app = test_app();
    let (status, body) = get_request(&app, "/api/experiments/nonexistent").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("not found"));
}

#[tokio::test]
async fn test_validation_empty_name() {
    let app = test_app();
    let (status, body) =
        json_request(&app, Method::POST, "/api/experiments", json!({"name": ""})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body["error"]["code"]
        .as_str()
        .unwrap()
        .contains("validation"));
}

#[tokio::test]
async fn test_validation_long_name() {
    let app = test_app();
    let long_name = "x".repeat(257);
    let (status, _) = json_request(
        &app,
        Method::POST,
        "/api/datasets",
        json!({"name": long_name}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn test_validation_bad_chunk_size() {
    let app = test_app();

    // Create experiment and dataset first
    let (_, exp_body) = json_request(
        &app,
        Method::POST,
        "/api/experiments",
        json!({"name": "exp"}),
    )
    .await;
    let exp_id = exp_body["data"]["id"].as_str().unwrap();

    let (_, ds_body) =
        json_request(&app, Method::POST, "/api/datasets", json!({"name": "ds"})).await;
    let ds_id = ds_body["data"]["id"].as_str().unwrap();

    // chunk_size = 0 should fail
    let (status, _) = json_request(
        &app,
        Method::POST,
        "/api/evaluations/configs",
        json!({
            "experiment_id": exp_id,
            "dataset_id": ds_id,
            "chunk_size": 0
        }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn test_add_documents_and_queries() {
    let app = test_app();

    // Create dataset
    let (_, ds_body) =
        json_request(&app, Method::POST, "/api/datasets", json!({"name": "ds"})).await;
    let ds_id = ds_body["data"]["id"].as_str().unwrap().to_string();

    // Add documents
    let (status, doc_body) = json_request(
        &app,
        Method::POST,
        &format!("/api/datasets/{ds_id}/documents"),
        json!({
            "documents": [
                {"content": "Document one content."},
                {"content": "Document two content."}
            ]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let docs = doc_body["data"].as_array().unwrap();
    assert_eq!(docs.len(), 2);

    // Add queries
    let (status, _) = json_request(
        &app,
        Method::POST,
        &format!("/api/datasets/{ds_id}/queries"),
        json!({
            "queries": [{
                "text": "test query",
                "judgments": [
                    {"document_id": docs[0]["id"].as_str().unwrap(), "relevance": 3.0}
                ]
            }]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn test_add_documents_empty_list() {
    let app = test_app();

    let (_, ds_body) =
        json_request(&app, Method::POST, "/api/datasets", json!({"name": "ds"})).await;
    let ds_id = ds_body["data"]["id"].as_str().unwrap();

    let (status, _) = json_request(
        &app,
        Method::POST,
        &format!("/api/datasets/{ds_id}/documents"),
        json!({"documents": []}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn test_full_evaluation_via_http() {
    let app = test_app();

    // Create experiment
    let (_, exp_body) = json_request(
        &app,
        Method::POST,
        "/api/experiments",
        json!({"name": "e2e"}),
    )
    .await;
    let exp_id = exp_body["data"]["id"].as_str().unwrap().to_string();

    // Create dataset
    let (_, ds_body) =
        json_request(&app, Method::POST, "/api/datasets", json!({"name": "ds"})).await;
    let ds_id = ds_body["data"]["id"].as_str().unwrap().to_string();

    // Add documents
    let (_, doc_body) = json_request(
        &app,
        Method::POST,
        &format!("/api/datasets/{ds_id}/documents"),
        json!({
            "documents": [
                {"content": "Rust is a systems programming language."},
                {"content": "Python is used in data science."},
                {"content": "The weather is nice today."}
            ]
        }),
    )
    .await;
    let docs = doc_body["data"].as_array().unwrap();

    // Add queries
    let (_, _) = json_request(
        &app,
        Method::POST,
        &format!("/api/datasets/{ds_id}/queries"),
        json!({
            "queries": [{
                "text": "programming language",
                "judgments": [
                    {"document_id": docs[0]["id"].as_str().unwrap(), "relevance": 3.0},
                    {"document_id": docs[1]["id"].as_str().unwrap(), "relevance": 1.0},
                    {"document_id": docs[2]["id"].as_str().unwrap(), "relevance": 0.0}
                ]
            }]
        }),
    )
    .await;

    // Create config
    let (_, cfg_body) = json_request(
        &app,
        Method::POST,
        "/api/evaluations/configs",
        json!({
            "experiment_id": exp_id,
            "dataset_id": ds_id,
            "chunk_size": 256,
            "chunk_overlap": 0,
            "retrieval_top_k": 3
        }),
    )
    .await;
    let cfg_id = cfg_body["data"]["id"].as_str().unwrap().to_string();

    // Create run
    let (status, run_body) = json_request(
        &app,
        Method::POST,
        "/api/evaluations/runs",
        json!({"config_id": cfg_id}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let run_id = run_body["data"]["id"].as_str().unwrap().to_string();
    assert_eq!(run_body["data"]["status"], "pending");

    // Execute run
    let (status, exec_body) = json_request(
        &app,
        Method::POST,
        &format!("/api/evaluations/runs/{run_id}/execute"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(exec_body["data"]["status"], "completed");
    assert!(!exec_body["data"]["results"].as_array().unwrap().is_empty());

    // Get results
    let (status, results_body) =
        get_request(&app, &format!("/api/evaluations/runs/{run_id}/results")).await;
    assert_eq!(status, StatusCode::OK);
    let results = results_body["data"].as_array().unwrap();
    // 4 per-query + 4 aggregate = 8
    assert_eq!(results.len(), 8);

    // Check aggregates
    let aggregates: Vec<_> = results.iter().filter(|r| r["query_id"].is_null()).collect();
    assert_eq!(aggregates.len(), 4);
    for agg in &aggregates {
        let val = agg["metric_value"].as_f64().unwrap();
        assert!((0.0..=1.0).contains(&val));
    }
}

#[tokio::test]
async fn test_add_queries_invalid_document_fk() {
    let app = test_app();

    let (_, ds_body) =
        json_request(&app, Method::POST, "/api/datasets", json!({"name": "ds"})).await;
    let ds_id = ds_body["data"]["id"].as_str().unwrap();

    let (status, body) = json_request(
        &app,
        Method::POST,
        &format!("/api/datasets/{ds_id}/queries"),
        json!({
            "queries": [{
                "text": "query with missing doc",
                "judgments": [
                    {"document_id": "nonexistent-doc-id", "relevance": 1.0}
                ]
            }]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}
