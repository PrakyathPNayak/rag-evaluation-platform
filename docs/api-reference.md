# API Reference

Base URL: `http://localhost:8080` (Rust server) and `http://localhost:8000` (Python sidecar)

All responses follow the envelope format:
```json
{
  "data": { ... },
  "error": null
}
```

On error:
```json
{
  "data": null,
  "error": {
    "code": "not_found",
    "message": "experiment abc not found"
  }
}
```

---

## Health

### `GET /health`

**Response:**
```json
{ "status": "ok" }
```

---

## Datasets

### `POST /api/datasets`

Create a new dataset.

**Request:**
```json
{
  "name": "MS MARCO Passage",
  "description": "500K passage retrieval dataset",
  "document_count": 500000
}
```

**Response (201):**
```json
{
  "data": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "name": "MS MARCO Passage",
    "description": "500K passage retrieval dataset",
    "document_count": 500000,
    "created_at": "2024-01-15T10:30:00+00:00",
    "updated_at": "2024-01-15T10:30:00+00:00"
  }
}
```

### `GET /api/datasets`

List all datasets.

**Response (200):**
```json
{
  "data": [
    {
      "id": "...",
      "name": "MS MARCO Passage",
      "description": "...",
      "document_count": 500000,
      "created_at": "...",
      "updated_at": "..."
    }
  ]
}
```

### `GET /api/datasets/:id`

Get a specific dataset.

**Response (200):**
```json
{
  "data": {
    "id": "...",
    "name": "MS MARCO Passage",
    "description": "...",
    "document_count": 500000,
    "created_at": "...",
    "updated_at": "..."
  }
}
```

---

## Experiments

### `POST /api/experiments`

Create a new experiment.

**Request:**
```json
{
  "name": "Chunk size comparison",
  "description": "Compare 256 vs 512 vs 1024 chunk sizes"
}
```

**Response (201):**
```json
{
  "data": {
    "id": "...",
    "name": "Chunk size comparison",
    "description": "Compare 256 vs 512 vs 1024 chunk sizes",
    "created_at": "...",
    "updated_at": "..."
  }
}
```

### `GET /api/experiments`

List all experiments.

### `GET /api/experiments/:id`

Get experiment with its evaluation configs.

**Response (200):**
```json
{
  "data": {
    "id": "...",
    "name": "Chunk size comparison",
    "description": "...",
    "created_at": "...",
    "updated_at": "...",
    "configs": [
      {
        "id": "...",
        "experiment_id": "...",
        "dataset_id": "...",
        "chunk_size": 512,
        "chunk_overlap": 64,
        "embedding_model": "mock",
        "retrieval_top_k": 10,
        "created_at": "..."
      }
    ]
  }
}
```

---

## Evaluations

### `POST /api/evaluations/configs`

Create an evaluation configuration.

**Request:**
```json
{
  "experiment_id": "...",
  "dataset_id": "...",
  "chunk_size": 512,
  "chunk_overlap": 64,
  "embedding_model": "mock",
  "retrieval_top_k": 10
}
```

**Response (201):**
```json
{
  "data": {
    "id": "...",
    "experiment_id": "...",
    "dataset_id": "...",
    "chunk_size": 512,
    "chunk_overlap": 64,
    "embedding_model": "mock",
    "retrieval_top_k": 10,
    "created_at": "..."
  }
}
```

### `POST /api/evaluations/runs`

Create and trigger an evaluation run.

**Request:**
```json
{
  "config_id": "..."
}
```

**Response (201):**
```json
{
  "data": {
    "id": "...",
    "config_id": "...",
    "status": "pending",
    "started_at": null,
    "finished_at": null,
    "created_at": "..."
  }
}
```

### `GET /api/evaluations/runs/:id`

Get a run with its metric results.

**Response (200):**
```json
{
  "data": {
    "id": "...",
    "config_id": "...",
    "status": "completed",
    "started_at": "...",
    "finished_at": "...",
    "created_at": "...",
    "results": [
      {
        "id": "...",
        "run_id": "...",
        "metric_name": "ndcg@10",
        "metric_value": 0.85,
        "details": null,
        "created_at": "..."
      }
    ]
  }
}
```

### `GET /api/evaluations/runs/:id/results`

Get metric results for a run.

**Response (200):**
```json
{
  "data": [
    {
      "id": "...",
      "run_id": "...",
      "metric_name": "ndcg@10",
      "metric_value": 0.85,
      "details": null,
      "created_at": "..."
    }
  ]
}
```

---

## Python Sidecar

### `GET /health`

**Response:**
```json
{ "status": "ok" }
```

### `POST /embed`

Generate embeddings for a batch of texts.

**Request:**
```json
{
  "texts": ["hello world", "another sentence"],
  "model": "mock"
}
```

**Response:**
```json
{
  "embeddings": [[0.1, -0.2, ...], [0.3, 0.1, ...]],
  "model": "mock",
  "dimensions": 384
}
```

### `POST /llm/generate`

Generate text from a prompt.

**Request:**
```json
{
  "prompt": "What is RAG?",
  "model": "mock",
  "max_tokens": 256
}
```

**Response:**
```json
{
  "text": "Mock LLM response for prompt: What is RAG?...",
  "model": "mock"
}
```
