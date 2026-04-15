# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2024-01-15

### Added

- Core Rust API server with Axum
- Experiment, dataset, and evaluation config CRUD endpoints
- Document and query management with relevance judgments
- Evaluation pipeline with mock embeddings
  - Fixed-size document chunking with configurable overlap
  - Deterministic mock embedding (character-frequency based)
  - Cosine similarity retrieval
  - IR metrics: NDCG, MRR, Precision@K, Recall@K
- Per-query and aggregate metric results
- Python sidecar with FastAPI for embedding and LLM services (mock implementations)
- SQLite persistence for all entities
- Docker Compose orchestration
- Comprehensive test suite (44 tests)
- Input validation on all create endpoints
- CI workflow with format, lint, and test checks

### Security

- CORS restricted to localhost in development
- Mutex lock poisoning handled with proper error propagation
