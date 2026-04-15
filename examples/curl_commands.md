# curl Examples

All examples assume the server is running on `http://localhost:8080`.

## Health Check

```bash
curl http://localhost:8080/health
```

## Create an Experiment

```bash
curl -X POST http://localhost:8080/api/experiments \
  -H 'Content-Type: application/json' \
  -d '{"name": "Chunk size comparison", "description": "Compare 256 vs 512 chunk sizes"}'
```

## List Experiments

```bash
curl http://localhost:8080/api/experiments
```

## Create a Dataset

```bash
curl -X POST http://localhost:8080/api/datasets \
  -H 'Content-Type: application/json' \
  -d '{"name": "Sample docs", "description": "Test documents"}'
```

## Add Documents to a Dataset

```bash
curl -X POST http://localhost:8080/api/datasets/{DATASET_ID}/documents \
  -H 'Content-Type: application/json' \
  -d '{
    "documents": [
      {"content": "Rust is a systems programming language."},
      {"content": "Python is great for data science."},
      {"content": "The weather is sunny today."}
    ]
  }'
```

## Add Queries with Relevance Judgments

```bash
curl -X POST http://localhost:8080/api/datasets/{DATASET_ID}/queries \
  -H 'Content-Type: application/json' \
  -d '{
    "queries": [
      {
        "text": "programming languages",
        "judgments": [
          {"document_id": "{DOC_1_ID}", "relevance": 3.0},
          {"document_id": "{DOC_2_ID}", "relevance": 2.0},
          {"document_id": "{DOC_3_ID}", "relevance": 0.0}
        ]
      }
    ]
  }'
```

## Create an Evaluation Config

```bash
curl -X POST http://localhost:8080/api/evaluations/configs \
  -H 'Content-Type: application/json' \
  -d '{
    "experiment_id": "{EXPERIMENT_ID}",
    "dataset_id": "{DATASET_ID}",
    "chunk_size": 256,
    "chunk_overlap": 0,
    "retrieval_top_k": 3
  }'
```

## Create an Evaluation Run

```bash
curl -X POST http://localhost:8080/api/evaluations/runs \
  -H 'Content-Type: application/json' \
  -d '{"config_id": "{CONFIG_ID}"}'
```

## Execute an Evaluation Run

```bash
curl -X POST http://localhost:8080/api/evaluations/runs/{RUN_ID}/execute
```

## Get Run with Results

```bash
curl http://localhost:8080/api/evaluations/runs/{RUN_ID}
```

## Get Metric Results Only

```bash
curl http://localhost:8080/api/evaluations/runs/{RUN_ID}/results
```
