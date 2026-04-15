#[allow(dead_code)]
mod chunker;
mod config;
mod db;
mod error;
#[allow(dead_code)]
mod metrics;
mod models;
mod routes;

use axum::routing::{get, post};
use axum::Router;
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let cfg = config::AppConfig::from_env();
    tracing::info!("starting server on {}", cfg.listen_addr());

    let database = db::Database::new(&cfg.database_path)?;

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        // Health
        .route("/health", get(routes::health::health_check))
        // Datasets
        .route(
            "/api/datasets",
            post(routes::datasets::create_dataset).get(routes::datasets::list_datasets),
        )
        .route("/api/datasets/{id}", get(routes::datasets::get_dataset))
        // Experiments
        .route(
            "/api/experiments",
            post(routes::experiments::create_experiment).get(routes::experiments::list_experiments),
        )
        .route(
            "/api/experiments/{id}",
            get(routes::experiments::get_experiment),
        )
        // Evaluations
        .route(
            "/api/evaluations/configs",
            post(routes::evaluations::create_config),
        )
        .route(
            "/api/evaluations/runs",
            post(routes::evaluations::create_run),
        )
        .route(
            "/api/evaluations/runs/{id}",
            get(routes::evaluations::get_run),
        )
        .route(
            "/api/evaluations/runs/{id}/results",
            get(routes::evaluations::get_run_results),
        )
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(database);

    let listener = TcpListener::bind(&cfg.listen_addr()).await?;
    tracing::info!("listening on {}", cfg.listen_addr());

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("failed to install CTRL+C handler");
    tracing::info!("shutdown signal received");
}
