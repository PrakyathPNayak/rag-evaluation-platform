# RAG Evaluation Platform

[![CI](https://github.com/PrakyathPNayak/rag-evaluation-platform/actions/workflows/ci.yml/badge.svg)](https://github.com/PrakyathPNayak/rag-evaluation-platform/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)

A platform for systematically evaluating Retrieval-Augmented Generation (RAG) pipelines. Compare chunking strategies, embedding models, and retrieval parameters side-by-side with quantitative IR metrics.

## Architecture

```
┌──────────────────────────────────────────────────────────┐
│                    HTTP Clients                          │
│          (curl, Python scripts, web UI)                  │
└──────────────┬───────────────────────────────────────────┘
               │
               ▼
┌──────────────────────┐       ┌───────────────────┐
│    Rust Server       │──────▶│  Python Sidecar   │
│    (Axum)            │  HTTP │  (FastAPI)        │
│    :8080             │◀──────│  :8000            │
│                      │       └───────────────────┘
│  ┌────────────────┐  │         • Embeddings
│  │ Evaluator      │  │         • LLM generation
│  │  ├─ Chunker    │  │
│  │  ├─ Embedder   │  │
│  │  ├─ Retriever  │  │
│  │  └─ Metrics    │  │
│  └────────────────┘  │
│          │           │
│          ▼           │
│     ┌────────┐       │
│     │ SQLite │       │
│     └────────┘       │
└──────────────────────┘
```

- **Rust Server** – core API, experiment management, evaluation pipeline, IR metrics, document chunking
- **Python Sidecar** – standalone FastAPI service with mock embedding and LLM endpoints (not yet wired to the Rust server; swap in real models before production use)
- **SQLite** – lightweight persistence for experiments, datasets, documents, queries, configs, runs, and metric results

## Quick Start

### Prerequisites

- Rust 1.75+ and Cargo
- Python 3.10+
- Docker & Docker Compose (optional)

### Run Locally

```bash
# Rust server
cd server && cargo run

# Python sidecar (in another terminal)
cd python-sidecar
pip install -r requirements.txt
uvicorn app.main:app --host 0.0.0.0 --port 8000
```

### Run with Docker Compose

```bash
docker compose up --build
```

### Run a Full Evaluation (curl)

```bash
# 1. Create experiment
curl -s -X POST localhost:8080/api/experiments \
  -H 'Content-Type: application/json' \
  -d '{"name":"test"}' | jq .data.id

# 2. Create dataset
curl -s -X POST localhost:8080/api/datasets \
  -H 'Content-Type: application/json' \
  -d '{"name":"docs"}' | jq .data.id

# 3. Add documents (use dataset ID from step 2)
curl -s -X POST localhost:8080/api/datasets/{DATASET_ID}/documents \
  -H 'Content-Type: application/json' \
  -d '{"documents":[{"content":"Rust is fast."},{"content":"Python is flexible."}]}'

# 4. Add queries with relevance judgments
curl -s -X POST localhost:8080/api/datasets/{DATASET_ID}/queries \
  -H 'Content-Type: application/json' \
  -d '{"queries":[{"text":"fast language","judgments":[{"document_id":"{DOC_ID}","relevance":3.0}]}]}'

# 5. Create config, create run, execute
curl -s -X POST localhost:8080/api/evaluations/configs \
  -H 'Content-Type: application/json' \
  -d '{"experiment_id":"{EXP_ID}","dataset_id":"{DS_ID}","chunk_size":256,"retrieval_top_k":3}'

curl -s -X POST localhost:8080/api/evaluations/runs \
  -H 'Content-Type: application/json' \
  -d '{"config_id":"{CFG_ID}"}'

curl -s -X POST localhost:8080/api/evaluations/runs/{RUN_ID}/execute | jq .
```

See [examples/](examples/) for a complete Python script and more curl examples.

## API Endpoints

### Health

| Method | Path      | Description         |
|--------|-----------|---------------------|
| GET    | `/health` | Server health check |

### Datasets

| Method | Path                            | Description                           |
|--------|---------------------------------|---------------------------------------|
| POST   | `/api/datasets`                 | Create a dataset                      |
| GET    | `/api/datasets`                 | List datasets                         |
| GET    | `/api/datasets/:id`             | Get dataset                           |
| POST   | `/api/datasets/:id/documents`   | Add documents to dataset              |
| POST   | `/api/datasets/:id/queries`     | Add queries with relevance judgments  |

### Experiments

| Method | Path                   | Description                      |
|--------|------------------------|----------------------------------|
| POST   | `/api/experiments`     | Create an experiment             |
| GET    | `/api/experiments`     | List experiments                 |
| GET    | `/api/experiments/:id` | Get experiment with its configs  |

### Evaluations

| Method | Path                                    | Description                          |
|--------|-----------------------------------------|--------------------------------------|
| POST   | `/api/evaluations/configs`              | Create evaluation config             |
| POST   | `/api/evaluations/runs`                 | Create a run (pending status)        |
| POST   | `/api/evaluations/runs/:id/execute`     | Execute evaluation (chunk→embed→rank→score) |
| GET    | `/api/evaluations/runs/:id`             | Get run with results                 |
| GET    | `/api/evaluations/runs/:id/results`     | Get metric results for run           |

### Python Sidecar

| Method | Path            | Description                |
|--------|-----------------|----------------------------|
| GET    | `/health`       | Sidecar health check       |
| POST   | `/embed`        | Generate embeddings        |
| POST   | `/llm/generate` | Generate LLM response      |

## Evaluation Pipeline

When you execute a run, the server:

1. **Loads** the evaluation config and associated dataset
2. **Chunks** all documents using fixed-size chunking (configurable size and overlap)
3. **Embeds** chunks and queries locally using deterministic mock heuristic embeddings (character-frequency vectors; the Rust server does not yet call the FastAPI Python sidecar)
4. **Ranks** chunks by cosine similarity to each query
5. **Deduplicates** chunks back to source documents
6. **Computes** per-query IR metrics: NDCG, MRR, Precision@K, Recall@K
7. **Aggregates** metrics across all queries
8. **Stores** all results in the database

### Metrics

| Metric       | Description                                          |
|--------------|------------------------------------------------------|
| NDCG@K       | Ranking quality weighted by position (TREC formula)  |
| MRR          | Reciprocal rank of first relevant result             |
| Precision@K  | Fraction of top-K that are relevant                  |
| Recall@K     | Fraction of all relevant docs found in top-K         |

See [docs/metrics.md](docs/metrics.md) for detailed formulas and examples.

## Running Tests

```bash
# All checks
./scripts/check_all.sh

# Rust tests (44 tests)
cargo test --workspace

# Python tests
cd python-sidecar && python3 -m pytest tests/ -v
```

## Configuration

See [docs/configuration.md](docs/configuration.md) for environment variables and parameter reference.

## Project Structure

```
rag-evaluation-platform/
├── Cargo.toml              # Workspace root
├── server/                 # Rust API server
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs         # Axum server setup & route wiring
│       ├── config.rs       # Environment config
│       ├── db.rs           # SQLite schema & queries
│       ├── models.rs       # Data models & validation
│       ├── error.rs        # Error types (404, 400, 422, 500)
│       ├── evaluator.rs    # Evaluation pipeline orchestration
│       ├── chunker.rs      # Document chunking strategies
│       ├── metrics.rs      # IR metrics (NDCG, MRR, P@K, R@K)
│       └── routes/         # HTTP route handlers
├── python-sidecar/         # Python FastAPI sidecar
│   ├── app/
│   └── tests/
├── examples/               # Usage examples
├── docs/                   # Documentation
├── .github/workflows/      # CI configuration
├── docker-compose.yml      # Container orchestration
└── scripts/                # Utility scripts
```

## Known Limitations

- Deterministic mock heuristic embeddings only in the Rust evaluator (the FastAPI Python sidecar is not yet wired into the evaluation pipeline, and its own endpoints also return mock responses)
- Synchronous evaluation pipeline executed via `tokio::task::spawn_blocking` (no async job queue / polling yet)
- No pagination on list endpoints
- No authentication

See [docs/known-issues.md](docs/known-issues.md) for details.

## License

[MIT](LICENSE)
