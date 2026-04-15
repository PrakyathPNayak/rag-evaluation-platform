use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection};

use crate::error::AppError;
use crate::models::*;

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

#[allow(dead_code)]
impl Database {
    pub fn new(path: &str) -> Result<Self, AppError> {
        let conn = Connection::open(path).map_err(AppError::Database)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        Ok(db)
    }

    pub fn in_memory() -> Result<Self, AppError> {
        let conn = Connection::open_in_memory().map_err(AppError::Database)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        Ok(db)
    }

    pub fn init_schema(&self) -> Result<(), AppError> {
        let conn = self.conn.lock().unwrap();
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
                metric_name  TEXT NOT NULL,
                metric_value REAL NOT NULL,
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

    pub fn create_experiment(&self, req: &CreateExperimentRequest) -> Result<Experiment, AppError> {
        let exp = Experiment {
            id: new_id(),
            name: req.name.clone(),
            description: req.description.clone(),
            created_at: now_iso(),
            updated_at: now_iso(),
        };
        let conn = self.conn.lock().unwrap();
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

    pub fn list_experiments(&self) -> Result<Vec<Experiment>, AppError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT id, name, description, created_at, updated_at FROM experiments ORDER BY created_at DESC")?;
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

    pub fn get_experiment(&self, id: &str) -> Result<Experiment, AppError> {
        let conn = self.conn.lock().unwrap();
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

    pub fn create_dataset(&self, req: &CreateDatasetRequest) -> Result<Dataset, AppError> {
        let ds = Dataset {
            id: new_id(),
            name: req.name.clone(),
            description: req.description.clone(),
            document_count: req.document_count.unwrap_or(0),
            created_at: now_iso(),
            updated_at: now_iso(),
        };
        let conn = self.conn.lock().unwrap();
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

    pub fn list_datasets(&self) -> Result<Vec<Dataset>, AppError> {
        let conn = self.conn.lock().unwrap();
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

    pub fn get_dataset(&self, id: &str) -> Result<Dataset, AppError> {
        let conn = self.conn.lock().unwrap();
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
    // Evaluation Configs
    // -----------------------------------------------------------------------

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
        let conn = self.conn.lock().unwrap();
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

    pub fn list_configs_for_experiment(
        &self,
        experiment_id: &str,
    ) -> Result<Vec<EvaluationConfig>, AppError> {
        let conn = self.conn.lock().unwrap();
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

    // -----------------------------------------------------------------------
    // Evaluation Runs
    // -----------------------------------------------------------------------

    pub fn create_evaluation_run(
        &self,
        req: &CreateEvaluationRunRequest,
    ) -> Result<EvaluationRun, AppError> {
        let run = EvaluationRun {
            id: new_id(),
            config_id: req.config_id.clone(),
            status: "pending".to_string(),
            started_at: None,
            finished_at: None,
            created_at: now_iso(),
        };
        let conn = self.conn.lock().unwrap();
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

    pub fn get_evaluation_run(&self, id: &str) -> Result<EvaluationRun, AppError> {
        let conn = self.conn.lock().unwrap();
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

    pub fn get_run_with_results(&self, id: &str) -> Result<EvaluationRunWithResults, AppError> {
        let run = self.get_evaluation_run(id)?;
        let results = self.get_metric_results(id)?;
        Ok(EvaluationRunWithResults { run, results })
    }

    // -----------------------------------------------------------------------
    // Metric Results
    // -----------------------------------------------------------------------

    pub fn create_metric_result(
        &self,
        run_id: &str,
        metric_name: &str,
        metric_value: f64,
        details: Option<&str>,
    ) -> Result<MetricResult, AppError> {
        let mr = MetricResult {
            id: new_id(),
            run_id: run_id.to_string(),
            metric_name: metric_name.to_string(),
            metric_value,
            details: details.map(|s| s.to_string()),
            created_at: now_iso(),
        };
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO metric_results (id, run_id, metric_name, metric_value, details, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                mr.id,
                mr.run_id,
                mr.metric_name,
                mr.metric_value,
                mr.details,
                mr.created_at
            ],
        )?;
        Ok(mr)
    }

    pub fn get_metric_results(&self, run_id: &str) -> Result<Vec<MetricResult>, AppError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, run_id, metric_name, metric_value, details, created_at
             FROM metric_results WHERE run_id = ?1 ORDER BY created_at ASC",
        )?;
        let rows = stmt
            .query_map(params![run_id], |row| {
                Ok(MetricResult {
                    id: row.get(0)?,
                    run_id: row.get(1)?,
                    metric_name: row.get(2)?,
                    metric_value: row.get(3)?,
                    details: row.get(4)?,
                    created_at: row.get(5)?,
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
}
