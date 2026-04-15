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

Error codes: `not_found` (404), `bad_request` (400), `validation_error` (422), `database_error` (500), `internal_error` (500).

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

**Validation:** `name` must be 1–256 characters.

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

### `GET /api/datasets/:id`

Get a specific dataset.

### `POST /api/datasets/:id/documents`

Add documents to a dataset.

**Request:**
```json
{
  "documents": [
    { "content": "Document text here...", "metadata": "{\"source\":\"web\"}" },
    { "content": "Another document..." }
  ]
}
```

**Validation:** At least one document required. Content must be 1 byte to 1 MB.

**Response (201):**
```json
{
  "data": [
    {
      "id": "...",
      "dataset_id": "...",
      "content": "Document text here...",
      "metadata": "{\"source\":\"web\"}",
      "created_at": "..."
    }
  ]
}
```

### `POST /api/datasets/:id/queries`

Add queries with relevance judgments.

**Request:**
```json
{
  "queries": [
    {
      "text": "What is RAG?",
      "judgments": [
        { "document_id": "doc-uuid", "relevance": 3.0 },
        { "document_id": "doc-uuid-2", "relevance": 1.0 }
      ]
    }
  ]
}
```

**Validation:** At least one query required. Query text must be 1 byte to 1 MB.

**Response (201):**
```json
{
  "data": [
    {
      "id": "...",
      "dataset_id": "...",
      "text": "What is RAG?",
      "created_at": "..."
    }
  ]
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

**Validation:** `name` must be 1–256 characters.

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

**Validation:**
- `chunk_size`: 1–10,000
- `chunk_overlap`: 0 to chunk_size−1
- `retrieval_top_k`: 1–1,000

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

Create an evaluation run (pending status).

**Request:**
```json
{
  "config_id": "..."
}
```

### `POST /api/evaluations/runs/:id/execute`

Execute the evaluation pipeline: chunk → embed → rank → score.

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
        "query_id": "...",
        "metric_name": "ndcg",
        "metric_value": 0.85,
        "k": 10,
        "details": null,
        "created_at": "..."
      }
    ]
  }
}
```

### `GET /api/evaluations/runs/:id`

Get a run with its metric results.

### `GET /api/evaluations/runs/:id/results`

Get metric results for a run.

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
