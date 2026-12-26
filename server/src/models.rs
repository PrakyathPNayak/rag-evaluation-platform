//! Data models and request/response types for the RAG evaluation platform.
//!
//! All domain entities (Experiment, Dataset, Document, Query, etc.) and their
//! corresponding create-request DTOs are defined here.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

// ---------------------------------------------------------------------------
// Experiment
// ---------------------------------------------------------------------------

/// A top-level experiment container grouping related evaluation configs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experiment {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Request body for creating an experiment.
#[derive(Debug, Deserialize)]
pub struct CreateExperimentRequest {
    pub name: String,
    pub description: Option<String>,
}

impl CreateExperimentRequest {
    /// Validate the request fields.
    pub fn validate(&self) -> Result<(), AppError> {
        validate_name(&self.name)?;
        Ok(())
    }
}

/// An experiment with its associated evaluation configs.
#[derive(Debug, Serialize)]
pub struct ExperimentWithConfigs {
    #[serde(flatten)]
    pub experiment: Experiment,
    pub configs: Vec<EvaluationConfig>,
}

// ---------------------------------------------------------------------------
// Dataset
// ---------------------------------------------------------------------------

/// A document collection used for evaluation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dataset {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub document_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// Request body for creating a dataset.
#[derive(Debug, Deserialize)]
pub struct CreateDatasetRequest {
    pub name: String,
    pub description: Option<String>,
    pub document_count: Option<i64>,
}

impl CreateDatasetRequest {
    /// Validate the request fields.
    pub fn validate(&self) -> Result<(), AppError> {
        validate_name(&self.name)?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Document
// ---------------------------------------------------------------------------

/// A document belonging to a dataset.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    pub dataset_id: String,
    pub content: String,
    pub metadata: String,
    pub created_at: String,
}

/// Request body for adding documents to a dataset.
#[derive(Debug, Deserialize)]
pub struct AddDocumentsRequest {
    pub documents: Vec<DocumentInput>,
}

/// A single document input in an add-documents request.
#[derive(Debug, Deserialize)]
pub struct DocumentInput {
    pub content: String,
    pub metadata: Option<String>,
}

impl AddDocumentsRequest {
    /// Validate the request fields.
    pub fn validate(&self) -> Result<(), AppError> {
        if self.documents.is_empty() {
            return Err(AppError::Validation(
                "at least one document is required".into(),
            ));
        }
        for (i, doc) in self.documents.iter().enumerate() {
            if doc.content.is_empty() || doc.content.len() > 1_048_576 {
                return Err(AppError::Validation(format!(
                    "document[{i}] content must be 1 byte to 1 MB"
                )));
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Query + Relevance Judgments
// ---------------------------------------------------------------------------

/// A query with its relevance judgments, belonging to a dataset.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Query {
    pub id: String,
    pub dataset_id: String,
    pub text: String,
    pub created_at: String,
}

/// A relevance judgment linking a query to a document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelevanceJudgment {
    pub query_id: String,
    pub document_id: String,
    pub relevance: f64,
}

/// Request body for adding queries with relevance judgments.
#[derive(Debug, Deserialize)]
pub struct AddQueriesRequest {
    pub queries: Vec<QueryInput>,
}

/// A single query input with its relevance judgments.
#[derive(Debug, Deserialize)]
pub struct QueryInput {
    pub text: String,
    pub judgments: Vec<JudgmentInput>,
}

/// A relevance judgment input referencing a document ID.
#[derive(Debug, Deserialize)]
pub struct JudgmentInput {
    pub document_id: String,
    pub relevance: f64,
}

impl AddQueriesRequest {
    /// Validate the request fields.
    pub fn validate(&self) -> Result<(), AppError> {
        if self.queries.is_empty() {
            return Err(AppError::Validation(
                "at least one query is required".into(),
            ));
        }
        for (i, q) in self.queries.iter().enumerate() {
            if q.text.is_empty() || q.text.len() > 1_048_576 {
                return Err(AppError::Validation(format!(
                    "query[{i}] text must be 1 byte to 1 MB"
                )));
            }
            for (j, judgment) in q.judgments.iter().enumerate() {
                if !judgment.relevance.is_finite() {
                    return Err(AppError::Validation(format!(
                        "query[{i}].judgments[{j}] relevance must be a finite number"
                    )));
                }
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// EvaluationConfig
// ---------------------------------------------------------------------------

/// An evaluation configuration linking an experiment and dataset with parameters.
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

/// Request body for creating an evaluation config.
#[derive(Debug, Deserialize)]
pub struct CreateEvaluationConfigRequest {
    pub experiment_id: String,
    pub dataset_id: String,
    pub chunk_size: Option<i64>,
    pub chunk_overlap: Option<i64>,
    pub embedding_model: Option<String>,
    pub retrieval_top_k: Option<i64>,
}

impl CreateEvaluationConfigRequest {
    /// Validate the request fields.
    pub fn validate(&self) -> Result<(), AppError> {
        let chunk_size = self.chunk_size.unwrap_or(512);
        let chunk_overlap = self.chunk_overlap.unwrap_or(64);
        let top_k = self.retrieval_top_k.unwrap_or(10);

        if !(1..=10_000).contains(&chunk_size) {
            return Err(AppError::Validation(
                "chunk_size must be between 1 and 10000".into(),
            ));
        }
        if chunk_overlap < 0 || chunk_overlap >= chunk_size {
            return Err(AppError::Validation(
                "chunk_overlap must be >= 0 and < chunk_size".into(),
            ));
        }
        if !(1..=1000).contains(&top_k) {
            return Err(AppError::Validation(
                "retrieval_top_k must be between 1 and 1000".into(),
            ));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// EvaluationRun
// ---------------------------------------------------------------------------

/// An individual evaluation execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationRun {
    pub id: String,
    pub config_id: String,
    pub status: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub created_at: String,
}

/// Request body for creating an evaluation run.
#[derive(Debug, Deserialize)]
pub struct CreateEvaluationRunRequest {
    pub config_id: String,
}

/// An evaluation run with its metric results.
#[derive(Debug, Serialize)]
pub struct EvaluationRunWithResults {
    #[serde(flatten)]
    pub run: EvaluationRun,
    pub results: Vec<MetricResult>,
}

// ---------------------------------------------------------------------------
// MetricResult
// ---------------------------------------------------------------------------

/// A computed metric value from an evaluation run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricResult {
    pub id: String,
    pub run_id: String,
    pub query_id: Option<String>,
    pub metric_name: String,
    pub metric_value: f64,
    pub k: Option<i64>,
    pub details: Option<String>,
    pub created_at: String,
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Generate a new UUID v4 string.
pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

/// Get the current time as an ISO 8601 / RFC 3339 string.
pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

/// Validate a name field (1-256 characters).
fn validate_name(name: &str) -> Result<(), AppError> {
    if name.is_empty() || name.len() > 256 {
        return Err(AppError::Validation(
            "name must be between 1 and 256 characters".into(),
        ));
    }
    Ok(())
}
