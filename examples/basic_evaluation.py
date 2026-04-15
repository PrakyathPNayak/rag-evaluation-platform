#!/usr/bin/env python3
"""Basic evaluation workflow using the RAG Evaluation Platform API.

Prerequisites:
    1. Start the Rust server:  cd server && cargo run
    2. Run this script:        python3 examples/basic_evaluation.py

This script demonstrates the full evaluation pipeline:
    Create experiment → Create dataset → Add documents → Add queries →
    Create config → Create run → Execute run → View results
"""

import json
import sys

try:
    import httpx
except ImportError:
    print("Install httpx:  pip install httpx")
    sys.exit(1)

BASE = "http://localhost:8080"


def main():
    client = httpx.Client(base_url=BASE, timeout=30)

    # 1. Health check
    r = client.get("/health")
    r.raise_for_status()
    print(f"Server healthy: {r.json()}")

    # 2. Create experiment
    r = client.post(
        "/api/experiments",
        json={"name": "Chunk size comparison", "description": "Compare 256 vs 512"},
    )
    r.raise_for_status()
    experiment = r.json()["data"]
    print(f"Created experiment: {experiment['id']}")

    # 3. Create dataset
    r = client.post(
        "/api/datasets",
        json={"name": "Sample docs", "description": "3 sample documents"},
    )
    r.raise_for_status()
    dataset = r.json()["data"]
    print(f"Created dataset: {dataset['id']}")

    # 4. Add documents
    r = client.post(
        f"/api/datasets/{dataset['id']}/documents",
        json={
            "documents": [
                {"content": "Rust is a systems programming language focused on safety, speed, and concurrency."},
                {"content": "Python is widely used in data science, machine learning, and web development."},
                {"content": "The weather forecast predicts sunny skies with temperatures around 75°F."},
            ]
        },
    )
    r.raise_for_status()
    docs = r.json()["data"]
    print(f"Added {len(docs)} documents")

    # 5. Add queries with relevance judgments
    r = client.post(
        f"/api/datasets/{dataset['id']}/queries",
        json={
            "queries": [
                {
                    "text": "What programming languages are good for performance?",
                    "judgments": [
                        {"document_id": docs[0]["id"], "relevance": 3.0},
                        {"document_id": docs[1]["id"], "relevance": 1.0},
                        {"document_id": docs[2]["id"], "relevance": 0.0},
                    ],
                },
                {
                    "text": "Tell me about machine learning tools",
                    "judgments": [
                        {"document_id": docs[0]["id"], "relevance": 0.0},
                        {"document_id": docs[1]["id"], "relevance": 3.0},
                        {"document_id": docs[2]["id"], "relevance": 0.0},
                    ],
                },
            ]
        },
    )
    r.raise_for_status()
    queries = r.json()["data"]
    print(f"Added {len(queries)} queries with relevance judgments")

    # 6. Create evaluation config
    r = client.post(
        "/api/evaluations/configs",
        json={
            "experiment_id": experiment["id"],
            "dataset_id": dataset["id"],
            "chunk_size": 256,
            "chunk_overlap": 0,
            "retrieval_top_k": 3,
        },
    )
    r.raise_for_status()
    config = r.json()["data"]
    print(f"Created config: {config['id']}")

    # 7. Create evaluation run
    r = client.post(
        "/api/evaluations/runs",
        json={"config_id": config["id"]},
    )
    r.raise_for_status()
    run = r.json()["data"]
    print(f"Created run: {run['id']} (status: {run['status']})")

    # 8. Execute the evaluation
    r = client.post(f"/api/evaluations/runs/{run['id']}/execute")
    r.raise_for_status()
    result = r.json()["data"]
    print(f"Run completed: {result['status']}")

    # 9. View results
    r = client.get(f"/api/evaluations/runs/{run['id']}/results")
    r.raise_for_status()
    metrics = r.json()["data"]

    print("\n--- Metric Results ---")
    for m in metrics:
        query_label = f"query={m['query_id'][:8]}..." if m.get("query_id") else "AGGREGATE"
        print(f"  {m['metric_name']:>15}@{m.get('k', '?'):<4} = {m['metric_value']:.4f}  ({query_label})")

    print("\nDone!")


if __name__ == "__main__":
    main()
