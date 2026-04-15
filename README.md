# RAG Evaluation Platform

A platform for systematically evaluating Retrieval-Augmented Generation (RAG) pipelines. Compare chunking strategies, embedding models, and retrieval parameters side-by-side with quantitative IR metrics.

## Architecture

```
┌──────────────┐       ┌───────────────────┐
│  Rust Server │──────▶│  Python Sidecar   │
│  (Axum)      │  HTTP │  (FastAPI)        │
│  :8080       │◀──────│  :8000            │
└──────┬───────┘       └───────────────────┘
       │                  • Embeddings
       │                  • LLM generation
       ▼
   ┌────────┐
   │ SQLite │
   └────────┘
```

- **Rust Server** – core API, experiment management, IR metrics computation, document chunking
- **Python Sidecar** – embedding generation and LLM inference (mock implementations, swap in real models)
- **SQLite** – lightweight persistence for experiments, datasets, configs, runs, and metric results

## Quick Start

### Prerequisites

- Rust 1.77+ and Cargo
- Python 3.10+
- Docker & Docker Compose (optional)

### Run Locally

```bash
# Rust server
cd server
cargo run

# Python sidecar (in another terminal)
cd python-sidecar
pip install -r requirements.txt
uvicorn app.main:app --host 0.0.0.0 --port 8000
```

### Run with Docker Compose

```bash
docker compose up --build
```

The Rust server is available at `http://localhost:8080` and the Python sidecar at `http://localhost:8000`.

## API Endpoints

### Health

| Method | Path      | Description         |
|--------|-----------|---------------------|
| GET    | `/health` | Server health check |

### Datasets

| Method | Path               | Description      |
|--------|--------------------|------------------|
| POST   | `/api/datasets`    | Create a dataset |
| GET    | `/api/datasets`    | List datasets    |
| GET    | `/api/datasets/:id`| Get dataset      |

### Experiments

| Method | Path                   | Description                      |
|--------|------------------------|----------------------------------|
| POST   | `/api/experiments`     | Create an experiment             |
| GET    | `/api/experiments`     | List experiments                 |
| GET    | `/api/experiments/:id` | Get experiment with its configs  |

### Evaluations

| Method | Path                                | Description                 |
|--------|-------------------------------------|-----------------------------|
| POST   | `/api/evaluations/configs`          | Create evaluation config    |
| POST   | `/api/evaluations/runs`             | Create/trigger a run        |
| GET    | `/api/evaluations/runs/:id`         | Get run with results        |
| GET    | `/api/evaluations/runs/:id/results` | Get metric results for run  |

### Python Sidecar

| Method | Path            | Description                |
|--------|-----------------|----------------------------|
| GET    | `/health`       | Sidecar health check       |
| POST   | `/embed`        | Generate embeddings        |
| POST   | `/llm/generate` | Generate LLM response      |

## Running Tests

```bash
# Rust tests
cargo test --workspace

# Python tests
cd python-sidecar
python3 -m pytest tests/ -v

# All checks
./scripts/check_all.sh
```

## Project Structure

```
rag-evaluation-platform/
├── Cargo.toml              # Workspace root
├── server/                 # Rust API server
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs         # Axum server setup
│       ├── config.rs       # Environment config
│       ├── db.rs           # SQLite schema & queries
│       ├── models.rs       # Data models
│       ├── routes/         # HTTP route handlers
│       ├── chunker.rs      # Document chunking
│       ├── metrics.rs      # IR metrics (NDCG, MRR, etc.)
│       └── error.rs        # Error types
├── python-sidecar/         # Python FastAPI sidecar
│   ├── app/
│   │   ├── main.py         # FastAPI application
│   │   ├── models.py       # Pydantic models
│   │   ├── embed.py        # Embedding service
│   │   └── llm.py          # LLM service
│   └── tests/
├── docs/                   # Documentation
├── docker-compose.yml      # Container orchestration
└── scripts/                # Utility scripts
```

## License

MIT
