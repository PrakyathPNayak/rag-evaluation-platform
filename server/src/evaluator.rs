//! Evaluation pipeline that ties together chunking, mock embedding, retrieval,
//! and IR metric computation.
//!
//! The [`Evaluator`] takes a run ID, loads the associated config and dataset from
//! the database, chunks documents, generates mock embeddings, ranks chunks by
//! cosine similarity for each query, and stores the computed metrics.

use std::collections::HashMap;

use crate::chunker;
use crate::db::Database;
use crate::error::AppError;
use crate::metrics;
use crate::models::now_iso;

/// Orchestrates end-to-end evaluation runs.
pub struct Evaluator {
    db: Database,
}

impl Evaluator {
    /// Create a new evaluator backed by the given database.
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Execute an evaluation run end-to-end.
    ///
    /// Steps:
    /// 1. Load run config and dataset.
    /// 2. Chunk all documents.
    /// 3. For each query, generate mock embeddings, rank chunks, compute metrics.
    /// 4. Store per-query and aggregate metrics.
    /// 5. Mark run as completed (or failed).
    pub fn execute(&self, run_id: &str) -> Result<(), AppError> {
        // Ensure run exists before transitioning status
        self.db.get_evaluation_run(run_id)?;

        // Mark run as started
        self.db
            .update_run_status(run_id, "running", Some(&now_iso()), None)?;

        let result = self.run_pipeline(run_id);

        match &result {
            Ok(()) => {
                self.db
                    .update_run_status(run_id, "completed", None, Some(&now_iso()))?;
            }
            Err(_) => {
                self.db
                    .update_run_status(run_id, "failed", None, Some(&now_iso()))?;
            }
        }

        result
    }

    fn run_pipeline(&self, run_id: &str) -> Result<(), AppError> {
        let run = self.db.get_evaluation_run(run_id)?;
        let config = self.db.get_evaluation_config(&run.config_id)?;
        let documents = self.db.list_documents(&config.dataset_id)?;
        let queries = self.db.list_queries(&config.dataset_id)?;

        if documents.is_empty() {
            return Err(AppError::BadRequest("dataset has no documents".to_string()));
        }
        if queries.is_empty() {
            return Err(AppError::BadRequest("dataset has no queries".to_string()));
        }

        let chunk_size = config.chunk_size as usize;
        let chunk_overlap = config.chunk_overlap as usize;
        let top_k = config.retrieval_top_k as usize;

        // Chunk documents and track which document each chunk came from
        let mut all_chunks: Vec<(String, String)> = Vec::new(); // (doc_id, chunk_text)
        for doc in &documents {
            let chunks = chunker::fixed_size_chunks(&doc.content, chunk_size, chunk_overlap);
            for chunk in chunks {
                all_chunks.push((doc.id.clone(), chunk));
            }
        }

        if all_chunks.is_empty() {
            return Err(AppError::BadRequest(
                "chunking produced no chunks".to_string(),
            ));
        }

        // Generate mock embeddings for all chunks
        let chunk_embeddings: Vec<Vec<f64>> = all_chunks
            .iter()
            .map(|(_, text)| mock_embed(text))
            .collect();

        // Per-query metric accumulators
        let mut ndcg_values = Vec::new();
        let mut mrr_values = Vec::new();
        let mut precision_values = Vec::new();
        let mut recall_values = Vec::new();

        for query in &queries {
            let judgments = self.db.get_judgments_for_query(&query.id)?;
            let relevance_map: HashMap<String, f64> = judgments
                .iter()
                .map(|j| (j.document_id.clone(), j.relevance))
                .collect();

            // Embed query
            let query_embedding = mock_embed(&query.text);

            // Score each chunk by cosine similarity
            let mut chunk_scores: Vec<(usize, f64)> = chunk_embeddings
                .iter()
                .enumerate()
                .map(|(i, emb)| (i, cosine_similarity(&query_embedding, emb)))
                .collect();

            // Sort by score descending
            chunk_scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

            // Take top-k, map to document IDs (deduplicate to first occurrence)
            let mut seen_docs = HashMap::new();
            let mut ranked_doc_ids = Vec::new();
            for &(chunk_idx, _score) in chunk_scores.iter() {
                let doc_id = &all_chunks[chunk_idx].0;
                if !seen_docs.contains_key(doc_id) {
                    seen_docs.insert(doc_id.clone(), ranked_doc_ids.len());
                    ranked_doc_ids.push(doc_id.clone());
                    if ranked_doc_ids.len() >= top_k {
                        break;
                    }
                }
            }

            // Compute metrics
            let relevance_scores: Vec<f64> = ranked_doc_ids
                .iter()
                .map(|doc_id| *relevance_map.get(doc_id).unwrap_or(&0.0))
                .collect();

            let relevant_flags: Vec<bool> = relevance_scores.iter().map(|&r| r > 0.0).collect();

            let total_relevant = relevance_map.values().filter(|&&r| r > 0.0).count();

            let ndcg_val = metrics::ndcg(&relevance_scores, top_k);
            let precision_val = metrics::precision_at_k(&relevant_flags, top_k);
            let recall_val = metrics::recall_at_k(&relevant_flags, total_relevant, top_k);

            // MRR: find first relevant position (1-based)
            let first_relevant: Vec<usize> = relevant_flags
                .iter()
                .enumerate()
                .filter(|(_, &r)| r)
                .map(|(i, _)| i + 1)
                .collect();
            let mrr_val = metrics::mrr(&first_relevant);

            let k_val = Some(top_k as i64);

            // Store per-query metrics
            self.db
                .create_metric_result(run_id, Some(&query.id), "ndcg", ndcg_val, k_val, None)?;
            self.db
                .create_metric_result(run_id, Some(&query.id), "mrr", mrr_val, k_val, None)?;
            self.db.create_metric_result(
                run_id,
                Some(&query.id),
                "precision",
                precision_val,
                k_val,
                None,
            )?;
            self.db.create_metric_result(
                run_id,
                Some(&query.id),
                "recall",
                recall_val,
                k_val,
                None,
            )?;

            ndcg_values.push(ndcg_val);
            mrr_values.push(mrr_val);
            precision_values.push(precision_val);
            recall_values.push(recall_val);
        }

        // Store aggregate metrics
        let k_val = Some(top_k as i64);
        self.db
            .create_metric_result(run_id, None, "avg_ndcg", mean(&ndcg_values), k_val, None)?;
        self.db
            .create_metric_result(run_id, None, "avg_mrr", mean(&mrr_values), k_val, None)?;
        self.db.create_metric_result(
            run_id,
            None,
            "avg_precision",
            mean(&precision_values),
            k_val,
            None,
        )?;
        self.db.create_metric_result(
            run_id,
            None,
            "avg_recall",
            mean(&recall_values),
            k_val,
            None,
        )?;

        Ok(())
    }
}

/// Simple deterministic mock embedding based on character frequencies.
///
/// Produces a 32-dimensional vector from the ASCII character distribution of the
/// input text. This is not useful for real retrieval but enables end-to-end
/// pipeline testing without requiring a model.
fn mock_embed(text: &str) -> Vec<f64> {
    let dim = 32;
    let mut vec = vec![0.0f64; dim];
    for (i, byte) in text.bytes().enumerate() {
        let idx = (byte as usize + i) % dim;
        vec[idx] += 1.0;
    }
    // L2-normalize
    let norm: f64 = vec.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm > 0.0 {
        for v in &mut vec {
            *v /= norm;
        }
    }
    vec
}

/// Cosine similarity between two vectors.
fn cosine_similarity(a: &[f64], b: &[f64]) -> f64 {
    let dot: f64 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f64 = a.iter().map(|x| x * x).sum::<f64>().sqrt();
    let norm_b: f64 = b.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm_a == 0.0 || norm_b == 0.0 || !norm_a.is_finite() || !norm_b.is_finite() {
        return 0.0;
    }
    let sim = dot / (norm_a * norm_b);
    if sim.is_finite() {
        sim
    } else {
        0.0
    }
}

/// Arithmetic mean of a slice of f64 values.
fn mean(values: &[f64]) -> f64 {
    let finite: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if finite.is_empty() {
        return 0.0;
    }
    finite.iter().sum::<f64>() / finite.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::*;

    #[test]
    fn test_mock_embed_deterministic() {
        let a = mock_embed("hello world");
        let b = mock_embed("hello world");
        assert_eq!(a, b);
    }

    #[test]
    fn test_mock_embed_normalized() {
        let v = mock_embed("test");
        let norm: f64 = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        assert!((norm - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_cosine_similarity_identical() {
        let v = mock_embed("same");
        assert!((cosine_similarity(&v, &v) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_cosine_similarity_different() {
        let a = mock_embed("alpha bravo charlie");
        let b = mock_embed("delta echo foxtrot");
        let sim = cosine_similarity(&a, &b);
        assert!(sim < 1.0);
    }

    #[test]
    fn test_end_to_end_evaluation() {
        let db = Database::in_memory().unwrap();

        // Create experiment + dataset
        let exp = db
            .create_experiment(&CreateExperimentRequest {
                name: "e2e test".into(),
                description: None,
            })
            .unwrap();
        let ds = db
            .create_dataset(&CreateDatasetRequest {
                name: "test ds".into(),
                description: None,
                document_count: None,
            })
            .unwrap();

        // Add documents
        let docs = db
            .add_documents(
                &ds.id,
                &[
                    DocumentInput {
                        content: "Rust is a systems programming language focused on safety and performance.".into(),
                        metadata: None,
                    },
                    DocumentInput {
                        content: "Python is a high-level programming language known for its readability.".into(),
                        metadata: None,
                    },
                    DocumentInput {
                        content: "The weather in Seattle is often rainy and overcast.".into(),
                        metadata: None,
                    },
                ],
            )
            .unwrap();

        // Add queries with relevance judgments
        db.add_queries(
            &ds.id,
            &[QueryInput {
                text: "programming language".into(),
                judgments: vec![
                    JudgmentInput {
                        document_id: docs[0].id.clone(),
                        relevance: 3.0,
                    },
                    JudgmentInput {
                        document_id: docs[1].id.clone(),
                        relevance: 2.0,
                    },
                    JudgmentInput {
                        document_id: docs[2].id.clone(),
                        relevance: 0.0,
                    },
                ],
            }],
        )
        .unwrap();

        // Create config and run
        let cfg = db
            .create_evaluation_config(&CreateEvaluationConfigRequest {
                experiment_id: exp.id,
                dataset_id: ds.id,
                chunk_size: Some(256),
                chunk_overlap: Some(0),
                embedding_model: None,
                retrieval_top_k: Some(3),
            })
            .unwrap();
        let run = db
            .create_evaluation_run(&CreateEvaluationRunRequest { config_id: cfg.id })
            .unwrap();

        // Execute evaluation
        let evaluator = Evaluator::new(db.clone());
        evaluator.execute(&run.id).unwrap();

        // Check run status
        let finished_run = db.get_evaluation_run(&run.id).unwrap();
        assert_eq!(finished_run.status, "completed");
        assert!(finished_run.started_at.is_some());
        assert!(finished_run.finished_at.is_some());

        // Check metric results exist
        let results = db.get_metric_results(&run.id).unwrap();
        assert!(!results.is_empty());

        // Should have per-query metrics (4) + aggregate metrics (4) = 8
        assert_eq!(results.len(), 8);

        // Check aggregate metrics exist and are valid
        let agg: Vec<_> = results.iter().filter(|r| r.query_id.is_none()).collect();
        assert_eq!(agg.len(), 4);
        for m in &agg {
            assert!(m.metric_value >= 0.0 && m.metric_value <= 1.0);
        }
    }

    #[test]
    fn test_evaluation_no_documents() {
        let db = Database::in_memory().unwrap();
        let exp = db
            .create_experiment(&CreateExperimentRequest {
                name: "exp".into(),
                description: None,
            })
            .unwrap();
        let ds = db
            .create_dataset(&CreateDatasetRequest {
                name: "empty".into(),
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

        let evaluator = Evaluator::new(db.clone());
        let result = evaluator.execute(&run.id);
        assert!(result.is_err());

        let failed_run = db.get_evaluation_run(&run.id).unwrap();
        assert_eq!(failed_run.status, "failed");
    }
}
