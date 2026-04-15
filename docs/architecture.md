# Architecture

## Overview

The RAG Evaluation Platform is a two-service architecture for evaluating Retrieval-Augmented Generation pipelines.

## Services

### Rust Server (rageval-server)

The core API server built with [Axum](https://github.com/tokio-rs/axum). Responsibilities:

- **Experiment management** – CRUD for experiments, datasets, evaluation configs, and runs
- **Document chunking** – Fixed-size and sentence-based chunking with configurable overlap
- **IR metrics computation** – NDCG, MRR, Precision@K, Recall@K
- **Persistence** – SQLite via rusqlite with bundled SQLite

**Key design decisions:**
- `Arc<Mutex<Connection>>` for thread-safe SQLite access (suitable for moderate concurrency)
- All IDs are UUIDs generated server-side
- Timestamps in ISO 8601 / RFC 3339 format
- Stateless HTTP handlers with database passed via Axum state

### Python Sidecar (rageval-python)

A lightweight FastAPI service for ML operations:

- **Embedding generation** – Batch text-to-vector conversion (mock: 384-dim random vectors)
- **LLM inference** – Text generation (mock: echo response)

This sidecar pattern allows the Rust server to remain fast and memory-efficient while offloading Python-heavy ML workloads.

## Data Flow

```
1. User creates an Experiment
2. User uploads/creates a Dataset
3. User creates an EvaluationConfig (links experiment + dataset + parameters)
4. User triggers an EvaluationRun
5. Server chunks documents (chunker.rs)
6. Server calls Python sidecar for embeddings
7. Server computes IR metrics (metrics.rs)
8. Results stored as MetricResults
```

## Database Schema

```
experiments ──< evaluation_configs >── datasets
                      │
                      ▼
               evaluation_runs
                      │
                      ▼
                metric_results
```

### Tables

| Table              | Purpose                                    |
|--------------------|--------------------------------------------|
| experiments        | Top-level experiment containers             |
| datasets           | Document collections for evaluation         |
| evaluation_configs | Parameter combinations to evaluate          |
| evaluation_runs    | Individual evaluation executions             |
| metric_results     | Computed metrics for each run               |

## Technology Choices

| Component   | Technology  | Rationale                                    |
|-------------|-------------|----------------------------------------------|
| API Server  | Rust + Axum | Performance, type safety, async runtime      |
| ML Sidecar  | Python + FastAPI | Access to ML ecosystem (PyTorch, HF, etc.) |
| Database    | SQLite      | Zero-config, embedded, sufficient for eval   |
| IPC         | HTTP/JSON   | Simple, debuggable, language-agnostic        |
