# Configuration Reference

The RAG Evaluation Platform is configured via environment variables.

## Rust Server

| Variable          | Default               | Description                          |
|-------------------|-----------------------|--------------------------------------|
| `RAGEVAL_HOST`    | `0.0.0.0`            | Server bind address                  |
| `RAGEVAL_PORT`    | `8080`                | Server port                          |
| `RAGEVAL_DB_PATH` | `rageval.db`          | SQLite database file path            |
| `RAGEVAL_PYTHON_URL` | `http://localhost:8000` | Python sidecar URL (reserved)    |

### Example

```bash
RAGEVAL_HOST=127.0.0.1 RAGEVAL_PORT=9090 RAGEVAL_DB_PATH=./data/eval.db cargo run
```

## Python Sidecar

The Python sidecar uses Uvicorn defaults:

```bash
uvicorn app.main:app --host 0.0.0.0 --port 8000
```

## Evaluation Config Parameters

When creating an evaluation config, these parameters control the pipeline:

| Parameter         | Default | Range       | Description                              |
|-------------------|---------|-------------|------------------------------------------|
| `chunk_size`      | 512     | 1–10,000   | Characters per chunk                     |
| `chunk_overlap`   | 64      | 0–chunk_size-1 | Overlapping characters between chunks |
| `embedding_model` | `mock`  | —           | Embedding model name (mock for testing)  |
| `retrieval_top_k` | 10      | 1–1,000    | Number of top results to retrieve        |

## Docker Compose

See `docker-compose.yml` for container configuration. Environment variables can be
set in a `.env` file or passed directly:

```bash
RAGEVAL_PORT=9090 docker compose up
```
