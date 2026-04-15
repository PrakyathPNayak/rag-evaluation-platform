use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ---------------------------------------------------------------------------
// Experiment
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experiment {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateExperimentRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ExperimentWithConfigs {
    #[serde(flatten)]
    pub experiment: Experiment,
    pub configs: Vec<EvaluationConfig>,
}

// ---------------------------------------------------------------------------
// Dataset
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dataset {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub document_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateDatasetRequest {
    pub name: String,
    pub description: Option<String>,
    pub document_count: Option<i64>,
}

// ---------------------------------------------------------------------------
// EvaluationConfig
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationConfig {
    pub id: String,
    pub experiment_id: String,
    pub dataset_id: String,
    pub chunk_size: i64,
    pub chunk_overlap: i64,
    pub embedding_model: String,
    pub retrieval_top_k: i64,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateEvaluationConfigRequest {
    pub experiment_id: String,
    pub dataset_id: String,
    pub chunk_size: Option<i64>,
    pub chunk_overlap: Option<i64>,
    pub embedding_model: Option<String>,
    pub retrieval_top_k: Option<i64>,
}

// ---------------------------------------------------------------------------
// EvaluationRun
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationRun {
    pub id: String,
    pub config_id: String,
    pub status: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateEvaluationRunRequest {
    pub config_id: String,
}

#[derive(Debug, Serialize)]
pub struct EvaluationRunWithResults {
    #[serde(flatten)]
    pub run: EvaluationRun,
    pub results: Vec<MetricResult>,
}

// ---------------------------------------------------------------------------
// MetricResult
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricResult {
    pub id: String,
    pub run_id: String,
    pub metric_name: String,
    pub metric_value: f64,
    pub details: Option<String>,
    pub created_at: String,
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}
