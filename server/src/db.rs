//! SQLite database layer for the RAG evaluation platform.
//!
//! Wraps a `rusqlite::Connection` behind `Arc<Mutex<>>` for thread-safe access
//! from Axum's async handlers. Provides CRUD operations for all domain entities.

use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection};

use crate::error::AppError;
use crate::models::*;

/// Thread-safe SQLite database handle.
#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    /// Open (or create) a database at the given file path.
    pub fn new(path: &str) -> Result<Self, AppError> {
        let conn = Connection::open(path).map_err(AppError::Database)?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(AppError::Database)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        Ok(db)
    }

    /// Create an in-memory database (for testing).
    pub fn in_memory() -> Result<Self, AppError> {
        let conn = Connection::open_in_memory().map_err(AppError::Database)?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(AppError::Database)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        Ok(db)
    }

    /// Create all tables if they do not already exist.
    pub fn init_schema(&self) -> Result<(), AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS experiments (
                id          TEXT PRIMARY KEY,
                name        TEXT NOT NULL,
                description TEXT,
                created_at  TEXT NOT NULL,
                updated_at  TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS datasets (
                id             TEXT PRIMARY KEY,
                name           TEXT NOT NULL,
                description    TEXT,
                document_count INTEGER NOT NULL DEFAULT 0,
                created_at     TEXT NOT NULL,
                updated_at     TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS documents (
                id         TEXT PRIMARY KEY,
                dataset_id TEXT NOT NULL REFERENCES datasets(id),
                content    TEXT NOT NULL,
                metadata   TEXT NOT NULL DEFAULT '{}',
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS queries (
                id         TEXT PRIMARY KEY,
                dataset_id TEXT NOT NULL REFERENCES datasets(id),
                text       TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS relevance_judgments (
                query_id    TEXT NOT NULL REFERENCES queries(id),
                document_id TEXT NOT NULL REFERENCES documents(id),
                relevance   REAL NOT NULL DEFAULT 1.0,
                PRIMARY KEY (query_id, document_id)
            );

            CREATE TABLE IF NOT EXISTS evaluation_configs (
                id              TEXT PRIMARY KEY,
                experiment_id   TEXT NOT NULL REFERENCES experiments(id),
                dataset_id      TEXT NOT NULL REFERENCES datasets(id),
                chunk_size      INTEGER NOT NULL DEFAULT 512,
                chunk_overlap   INTEGER NOT NULL DEFAULT 64,
                embedding_model TEXT NOT NULL DEFAULT 'mock',
                retrieval_top_k INTEGER NOT NULL DEFAULT 10,
                created_at      TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS evaluation_runs (
                id          TEXT PRIMARY KEY,
                config_id   TEXT NOT NULL REFERENCES evaluation_configs(id),
                status      TEXT NOT NULL DEFAULT 'pending',
                started_at  TEXT,
                finished_at TEXT,
                created_at  TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS metric_results (
                id           TEXT PRIMARY KEY,
                run_id       TEXT NOT NULL REFERENCES evaluation_runs(id),
                query_id     TEXT,
                metric_name  TEXT NOT NULL,
                metric_value REAL NOT NULL,
                k            INTEGER,
                details      TEXT,
                created_at   TEXT NOT NULL
            );
            ",
        )
        .map_err(AppError::Database)?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Experiments
    // -----------------------------------------------------------------------

    /// Create a new experiment.
    pub fn create_experiment(&self, req: &CreateExperimentRequest) -> Result<Experiment, AppError> {
        let exp = Experiment {
            id: new_id(),
            name: req.name.clone(),
            description: req.description.clone(),
            created_at: now_iso(),
            updated_at: now_iso(),
        };
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        conn.execute(
            "INSERT INTO experiments (id, name, description, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                exp.id,
                exp.name,
                exp.description,
                exp.created_at,
                exp.updated_at
            ],
        )?;
        Ok(exp)
    }

    /// List all experiments ordered by creation date descending.
    pub fn list_experiments(&self) -> Result<Vec<Experiment>, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        let mut stmt = conn.prepare(
            "SELECT id, name, description, created_at, updated_at FROM experiments ORDER BY created_at DESC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Experiment {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Get a single experiment by ID.
    pub fn get_experiment(&self, id: &str) -> Result<Experiment, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        conn.query_row(
            "SELECT id, name, description, created_at, updated_at FROM experiments WHERE id = ?1",
            params![id],
            |row| {
                Ok(Experiment {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("experiment {id} not found"))
            }
            other => AppError::Database(other),
        })
    }

    /// Get an experiment together with its evaluation configs.
    pub fn get_experiment_with_configs(&self, id: &str) -> Result<ExperimentWithConfigs, AppError> {
        let experiment = self.get_experiment(id)?;
        let configs = self.list_configs_for_experiment(id)?;
        Ok(ExperimentWithConfigs {
            experiment,
            configs,
        })
    }

    // -----------------------------------------------------------------------
    // Datasets
    // -----------------------------------------------------------------------

    /// Create a new dataset.
    pub fn create_dataset(&self, req: &CreateDatasetRequest) -> Result<Dataset, AppError> {
        let ds = Dataset {
            id: new_id(),
            name: req.name.clone(),
            description: req.description.clone(),
            document_count: req.document_count.unwrap_or(0),
            created_at: now_iso(),
            updated_at: now_iso(),
        };
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        conn.execute(
            "INSERT INTO datasets (id, name, description, document_count, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                ds.id,
                ds.name,
                ds.description,
                ds.document_count,
                ds.created_at,
                ds.updated_at
            ],
        )?;
        Ok(ds)
    }

    /// List all datasets ordered by creation date descending.
    pub fn list_datasets(&self) -> Result<Vec<Dataset>, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        let mut stmt = conn.prepare(
            "SELECT id, name, description, document_count, created_at, updated_at FROM datasets ORDER BY created_at DESC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Dataset {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    document_count: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Get a single dataset by ID.
    pub fn get_dataset(&self, id: &str) -> Result<Dataset, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        conn.query_row(
            "SELECT id, name, description, document_count, created_at, updated_at FROM datasets WHERE id = ?1",
            params![id],
            |row| {
                Ok(Dataset {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    document_count: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("dataset {id} not found"))
            }
            other => AppError::Database(other),
        })
    }

    // -----------------------------------------------------------------------
    // Documents
    // -----------------------------------------------------------------------

    /// Add documents to a dataset, updating the dataset's document_count.
    pub fn add_documents(
        &self,
        dataset_id: &str,
        docs: &[DocumentInput],
    ) -> Result<Vec<Document>, AppError> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        let tx = conn.transaction().map_err(AppError::Database)?;
        let now = now_iso();
        let mut result = Vec::with_capacity(docs.len());
        for doc in docs {
            let d = Document {
                id: new_id(),
                dataset_id: dataset_id.to_string(),
                content: doc.content.clone(),
                metadata: doc.metadata.clone().unwrap_or_else(|| "{}".to_string()),
                created_at: now.clone(),
            };
            tx.execute(
                "INSERT INTO documents (id, dataset_id, content, metadata, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![d.id, d.dataset_id, d.content, d.metadata, d.created_at],
            )?;
            result.push(d);
        }
        tx.execute(
            "UPDATE datasets SET document_count = (SELECT COUNT(*) FROM documents WHERE dataset_id = ?1), updated_at = ?2 WHERE id = ?1",
            params![dataset_id, now],
        )?;
        tx.commit().map_err(AppError::Database)?;
        Ok(result)
    }

    /// List all documents for a given dataset.
    pub fn list_documents(&self, dataset_id: &str) -> Result<Vec<Document>, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        let mut stmt = conn.prepare(
            "SELECT id, dataset_id, content, metadata, created_at FROM documents WHERE dataset_id = ?1 ORDER BY created_at ASC",
        )?;
        let rows = stmt
            .query_map(params![dataset_id], |row| {
                Ok(Document {
                    id: row.get(0)?,
                    dataset_id: row.get(1)?,
                    content: row.get(2)?,
                    metadata: row.get(3)?,
                    created_at: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    // -----------------------------------------------------------------------
    // Queries + Relevance Judgments
    // -----------------------------------------------------------------------

    /// Add queries with relevance judgments to a dataset.
    pub fn add_queries(
        &self,
        dataset_id: &str,
        queries: &[QueryInput],
    ) -> Result<Vec<Query>, AppError> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        let tx = conn.transaction().map_err(AppError::Database)?;
        let now = now_iso();
        let mut result = Vec::with_capacity(queries.len());
        for q in queries {
            let query = Query {
                id: new_id(),
                dataset_id: dataset_id.to_string(),
                text: q.text.clone(),
                created_at: now.clone(),
            };
            tx.execute(
                "INSERT INTO queries (id, dataset_id, text, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![query.id, query.dataset_id, query.text, query.created_at],
            )?;
            for j in &q.judgments {
                let doc_exists: bool = tx
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM documents WHERE id = ?1 AND dataset_id = ?2)",
                        params![j.document_id, dataset_id],
                        |row| row.get(0),
                    )
                    .map_err(AppError::Database)?;
                if !doc_exists {
                    return Err(AppError::NotFound(format!(
                        "document {} not found in dataset {dataset_id}",
                        j.document_id
                    )));
                }
                tx.execute(
                    "INSERT INTO relevance_judgments (query_id, document_id, relevance) VALUES (?1, ?2, ?3)",
                    params![query.id, j.document_id, j.relevance],
                )?;
            }
            result.push(query);
        }
        tx.commit().map_err(AppError::Database)?;
        Ok(result)
    }

    /// List all queries for a given dataset.
    pub fn list_queries(&self, dataset_id: &str) -> Result<Vec<Query>, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        let mut stmt = conn.prepare(
            "SELECT id, dataset_id, text, created_at FROM queries WHERE dataset_id = ?1 ORDER BY created_at ASC",
        )?;
        let rows = stmt
            .query_map(params![dataset_id], |row| {
                Ok(Query {
                    id: row.get(0)?,
                    dataset_id: row.get(1)?,
                    text: row.get(2)?,
                    created_at: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Get relevance judgments for a specific query.
    pub fn get_judgments_for_query(
        &self,
        query_id: &str,
    ) -> Result<Vec<RelevanceJudgment>, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        let mut stmt = conn.prepare(
            "SELECT query_id, document_id, relevance FROM relevance_judgments WHERE query_id = ?1",
        )?;
        let rows = stmt
            .query_map(params![query_id], |row| {
                Ok(RelevanceJudgment {
                    query_id: row.get(0)?,
                    document_id: row.get(1)?,
                    relevance: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    // -----------------------------------------------------------------------
    // Evaluation Configs
    // -----------------------------------------------------------------------

    /// Create a new evaluation configuration.
    pub fn create_evaluation_config(
        &self,
        req: &CreateEvaluationConfigRequest,
    ) -> Result<EvaluationConfig, AppError> {
        // Verify references exist
        self.get_experiment(&req.experiment_id)?;
        self.get_dataset(&req.dataset_id)?;

        let cfg = EvaluationConfig {
            id: new_id(),
            experiment_id: req.experiment_id.clone(),
            dataset_id: req.dataset_id.clone(),
            chunk_size: req.chunk_size.unwrap_or(512),
            chunk_overlap: req.chunk_overlap.unwrap_or(64),
            embedding_model: req.embedding_model.clone().unwrap_or("mock".to_string()),
            retrieval_top_k: req.retrieval_top_k.unwrap_or(10),
            created_at: now_iso(),
        };
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        conn.execute(
            "INSERT INTO evaluation_configs (id, experiment_id, dataset_id, chunk_size, chunk_overlap, embedding_model, retrieval_top_k, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                cfg.id,
                cfg.experiment_id,
                cfg.dataset_id,
                cfg.chunk_size,
                cfg.chunk_overlap,
                cfg.embedding_model,
                cfg.retrieval_top_k,
                cfg.created_at
            ],
        )?;
        Ok(cfg)
    }

    /// List evaluation configs for a given experiment.
    pub fn list_configs_for_experiment(
        &self,
        experiment_id: &str,
    ) -> Result<Vec<EvaluationConfig>, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        let mut stmt = conn.prepare(
            "SELECT id, experiment_id, dataset_id, chunk_size, chunk_overlap, embedding_model, retrieval_top_k, created_at
             FROM evaluation_configs WHERE experiment_id = ?1 ORDER BY created_at DESC",
        )?;
        let rows = stmt
            .query_map(params![experiment_id], |row| {
                Ok(EvaluationConfig {
                    id: row.get(0)?,
                    experiment_id: row.get(1)?,
                    dataset_id: row.get(2)?,
                    chunk_size: row.get(3)?,
                    chunk_overlap: row.get(4)?,
                    embedding_model: row.get(5)?,
                    retrieval_top_k: row.get(6)?,
                    created_at: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Get a single evaluation config by ID.
    pub fn get_evaluation_config(&self, id: &str) -> Result<EvaluationConfig, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        conn.query_row(
            "SELECT id, experiment_id, dataset_id, chunk_size, chunk_overlap, embedding_model, retrieval_top_k, created_at
             FROM evaluation_configs WHERE id = ?1",
            params![id],
            |row| {
                Ok(EvaluationConfig {
                    id: row.get(0)?,
                    experiment_id: row.get(1)?,
                    dataset_id: row.get(2)?,
                    chunk_size: row.get(3)?,
                    chunk_overlap: row.get(4)?,
                    embedding_model: row.get(5)?,
                    retrieval_top_k: row.get(6)?,
                    created_at: row.get(7)?,
                })
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("evaluation config {id} not found"))
            }
            other => AppError::Database(other),
        })
    }

    // -----------------------------------------------------------------------
    // Evaluation Runs
    // -----------------------------------------------------------------------

    /// Create a new evaluation run in `pending` status.
    pub fn create_evaluation_run(
        &self,
        req: &CreateEvaluationRunRequest,
    ) -> Result<EvaluationRun, AppError> {
        // Verify referenced config exists
        self.get_evaluation_config(&req.config_id)?;

        let run = EvaluationRun {
            id: new_id(),
            config_id: req.config_id.clone(),
            status: "pending".to_string(),
            started_at: None,
            finished_at: None,
            created_at: now_iso(),
        };
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        conn.execute(
            "INSERT INTO evaluation_runs (id, config_id, status, started_at, finished_at, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                run.id,
                run.config_id,
                run.status,
                run.started_at,
                run.finished_at,
                run.created_at
            ],
        )?;
        Ok(run)
    }

    /// Get a single evaluation run by ID.
    pub fn get_evaluation_run(&self, id: &str) -> Result<EvaluationRun, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        conn.query_row(
            "SELECT id, config_id, status, started_at, finished_at, created_at FROM evaluation_runs WHERE id = ?1",
            params![id],
            |row| {
                Ok(EvaluationRun {
                    id: row.get(0)?,
                    config_id: row.get(1)?,
                    status: row.get(2)?,
                    started_at: row.get(3)?,
                    finished_at: row.get(4)?,
                    created_at: row.get(5)?,
                })
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("evaluation run {id} not found"))
            }
            other => AppError::Database(other),
        })
    }

    /// Update evaluation run status and timestamps.
    pub fn update_run_status(
        &self,
        id: &str,
        status: &str,
        started_at: Option<&str>,
        finished_at: Option<&str>,
    ) -> Result<(), AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        conn.execute(
            "UPDATE evaluation_runs SET status = ?2, started_at = COALESCE(?3, started_at), finished_at = ?4 WHERE id = ?1",
            params![id, status, started_at, finished_at],
        )?;
        Ok(())
    }

    /// Get a run together with its metric results.
    pub fn get_run_with_results(&self, id: &str) -> Result<EvaluationRunWithResults, AppError> {
        let run = self.get_evaluation_run(id)?;
        let results = self.get_metric_results(id)?;
        Ok(EvaluationRunWithResults { run, results })
    }

    // -----------------------------------------------------------------------
    // Metric Results
    // -----------------------------------------------------------------------

    /// Store a computed metric result for a run.
    pub fn create_metric_result(
        &self,
        run_id: &str,
        query_id: Option<&str>,
        metric_name: &str,
        metric_value: f64,
        k: Option<i64>,
        details: Option<&str>,
    ) -> Result<MetricResult, AppError> {
        let mr = MetricResult {
            id: new_id(),
            run_id: run_id.to_string(),
            query_id: query_id.map(|s| s.to_string()),
            metric_name: metric_name.to_string(),
            metric_value,
            k,
            details: details.map(|s| s.to_string()),
            created_at: now_iso(),
        };
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        conn.execute(
            "INSERT INTO metric_results (id, run_id, query_id, metric_name, metric_value, k, details, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                mr.id,
                mr.run_id,
                mr.query_id,
                mr.metric_name,
                mr.metric_value,
                mr.k,
                mr.details,
                mr.created_at
            ],
        )?;
        Ok(mr)
    }

    /// Get all metric results for a given run.
    pub fn get_metric_results(&self, run_id: &str) -> Result<Vec<MetricResult>, AppError> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| AppError::Internal(format!("Database lock poisoned: {e}")))?;
        let mut stmt = conn.prepare(
            "SELECT id, run_id, query_id, metric_name, metric_value, k, details, created_at
             FROM metric_results WHERE run_id = ?1 ORDER BY created_at ASC",
        )?;
        let rows = stmt
            .query_map(params![run_id], |row| {
                Ok(MetricResult {
                    id: row.get(0)?,
                    run_id: row.get(1)?,
                    query_id: row.get(2)?,
                    metric_name: row.get(3)?,
                    metric_value: row.get(4)?,
                    k: row.get(5)?,
                    details: row.get(6)?,
                    created_at: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schema_creation() {
        let db = Database::in_memory().unwrap();
        // Schema should be idempotent
        db.init_schema().unwrap();
    }

    #[test]
    fn test_experiment_crud() {
        let db = Database::in_memory().unwrap();
        let exp = db
            .create_experiment(&CreateExperimentRequest {
                name: "test".into(),
                description: Some("desc".into()),
            })
            .unwrap();
        assert_eq!(exp.name, "test");

        let fetched = db.get_experiment(&exp.id).unwrap();
        assert_eq!(fetched.id, exp.id);

        let list = db.list_experiments().unwrap();
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn test_dataset_crud() {
        let db = Database::in_memory().unwrap();
        let ds = db
            .create_dataset(&CreateDatasetRequest {
                name: "ds1".into(),
                description: None,
                document_count: Some(100),
            })
            .unwrap();
        assert_eq!(ds.document_count, 100);

        let fetched = db.get_dataset(&ds.id).unwrap();
        assert_eq!(fetched.name, "ds1");

        let list = db.list_datasets().unwrap();
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn test_not_found() {
        let db = Database::in_memory().unwrap();
        let result = db.get_experiment("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_documents_crud() {
        let db = Database::in_memory().unwrap();
        let ds = db
            .create_dataset(&CreateDatasetRequest {
                name: "ds".into(),
                description: None,
                document_count: None,
            })
            .unwrap();

        let docs = db
            .add_documents(
                &ds.id,
                &[
                    DocumentInput {
                        content: "Hello world".into(),
                        metadata: None,
                    },
                    DocumentInput {
                        content: "Another doc".into(),
                        metadata: Some(r#"{"source":"test"}"#.into()),
                    },
                ],
            )
            .unwrap();
        assert_eq!(docs.len(), 2);

        let listed = db.list_documents(&ds.id).unwrap();
        assert_eq!(listed.len(), 2);

        // Dataset document_count should be updated
        let updated_ds = db.get_dataset(&ds.id).unwrap();
        assert_eq!(updated_ds.document_count, 2);
    }

    #[test]
    fn test_queries_and_judgments() {
        let db = Database::in_memory().unwrap();
        let ds = db
            .create_dataset(&CreateDatasetRequest {
                name: "ds".into(),
                description: None,
                document_count: None,
            })
            .unwrap();

        let docs = db
            .add_documents(
                &ds.id,
                &[
                    DocumentInput {
                        content: "Doc one".into(),
                        metadata: None,
                    },
                    DocumentInput {
                        content: "Doc two".into(),
                        metadata: None,
                    },
                ],
            )
            .unwrap();

        let queries = db
            .add_queries(
                &ds.id,
                &[QueryInput {
                    text: "test query".into(),
                    judgments: vec![
                        JudgmentInput {
                            document_id: docs[0].id.clone(),
                            relevance: 3.0,
                        },
                        JudgmentInput {
                            document_id: docs[1].id.clone(),
                            relevance: 1.0,
                        },
                    ],
                }],
            )
            .unwrap();
        assert_eq!(queries.len(), 1);

        let judgments = db.get_judgments_for_query(&queries[0].id).unwrap();
        assert_eq!(judgments.len(), 2);
    }

    #[test]
    fn test_metric_results_with_query_id() {
        let db = Database::in_memory().unwrap();
        let exp = db
            .create_experiment(&CreateExperimentRequest {
                name: "exp".into(),
                description: None,
            })
            .unwrap();
        let ds = db
            .create_dataset(&CreateDatasetRequest {
                name: "ds".into(),
                description: None,
                document_count: None,
            })
            .unwrap();
        let cfg = db
            .create_evaluation_config(&CreateEvaluationConfigRequest {
                experiment_id: exp.id,
                dataset_id: ds.id,
                chunk_size: None,
                chunk_overlap: None,
                embedding_model: None,
                retrieval_top_k: None,
            })
            .unwrap();
        let run = db
            .create_evaluation_run(&CreateEvaluationRunRequest { config_id: cfg.id })
            .unwrap();

        db.create_metric_result(&run.id, Some("q1"), "ndcg", 0.85, Some(10), None)
            .unwrap();
        db.create_metric_result(&run.id, None, "avg_ndcg", 0.85, Some(10), None)
            .unwrap();

        let results = db.get_metric_results(&run.id).unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].query_id.as_deref(), Some("q1"));
        assert!(results[1].query_id.is_none());
    }

    #[test]
    fn test_update_run_status() {
        let db = Database::in_memory().unwrap();
        let exp = db
            .create_experiment(&CreateExperimentRequest {
                name: "exp".into(),
                description: None,
            })
            .unwrap();
        let ds = db
            .create_dataset(&CreateDatasetRequest {
                name: "ds".into(),
                description: None,
                document_count: None,
            })
            .unwrap();
        let cfg = db
            .create_evaluation_config(&CreateEvaluationConfigRequest {
                experiment_id: exp.id,
                dataset_id: ds.id,
                chunk_size: None,
                chunk_overlap: None,
                embedding_model: None,
                retrieval_top_k: None,
            })
            .unwrap();
        let run = db
            .create_evaluation_run(&CreateEvaluationRunRequest { config_id: cfg.id })
            .unwrap();

        db.update_run_status(&run.id, "running", Some("2024-01-01T00:00:00Z"), None)
            .unwrap();
        let updated = db.get_evaluation_run(&run.id).unwrap();
        assert_eq!(updated.status, "running");
        assert!(updated.started_at.is_some());

        db.update_run_status(&run.id, "completed", None, Some("2024-01-01T00:01:00Z"))
            .unwrap();
        let finished = db.get_evaluation_run(&run.id).unwrap();
        assert_eq!(finished.status, "completed");
        assert!(finished.finished_at.is_some());
    }

    #[test]
    fn test_foreign_keys_enabled() {
        let db = Database::in_memory().unwrap();
        let enabled: i64 = {
            let conn = db.conn.lock().unwrap();
            conn.query_row("PRAGMA foreign_keys;", [], |row| row.get(0))
                .unwrap()
        };
        assert_eq!(enabled, 1);

        // Inserting a document with a nonexistent dataset_id must fail at SQLite level
        let err = db.add_documents(
            "nonexistent-dataset",
            &[DocumentInput {
                content: "orphan".into(),
                metadata: None,
            }],
        );
        assert!(err.is_err());
    }

    #[test]
    fn test_add_queries_rejects_invalid_or_cross_dataset_document_id() {
        let db = Database::in_memory().unwrap();
        let ds1 = db
            .create_dataset(&CreateDatasetRequest {
                name: "ds1".into(),
                description: None,
                document_count: None,
            })
            .unwrap();
        let ds2 = db
            .create_dataset(&CreateDatasetRequest {
                name: "ds2".into(),
                description: None,
                document_count: None,
            })
            .unwrap();
        let ds2_docs = db
            .add_documents(
                &ds2.id,
                &[DocumentInput {
                    content: "doc in ds2".into(),
                    metadata: None,
                }],
            )
            .unwrap();

        // Missing document ID
        let err = db.add_queries(
            &ds1.id,
            &[QueryInput {
                text: "q".into(),
                judgments: vec![JudgmentInput {
                    document_id: "missing-doc".into(),
                    relevance: 1.0,
                }],
            }],
        );
        assert!(matches!(err, Err(AppError::NotFound(_))));
        assert!(db.list_queries(&ds1.id).unwrap().is_empty());

        // Document belonging to another dataset
        let err = db.add_queries(
            &ds1.id,
            &[QueryInput {
                text: "q".into(),
                judgments: vec![JudgmentInput {
                    document_id: ds2_docs[0].id.clone(),
                    relevance: 2.0,
                }],
            }],
        );
        assert!(matches!(err, Err(AppError::NotFound(_))));
        assert!(db.list_queries(&ds1.id).unwrap().is_empty());
    }
}
