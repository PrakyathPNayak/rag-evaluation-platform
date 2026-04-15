import sys
import os

# Ensure the python-sidecar directory is in sys.path for imports
sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))

import pytest
from fastapi.testclient import TestClient

from app.main import app

client = TestClient(app)


def test_health():
    response = client.get("/health")
    assert response.status_code == 200
    data = response.json()
    assert data["status"] == "ok"


def test_embed():
    response = client.post(
        "/embed",
        json={"texts": ["hello world", "test sentence"], "model": "mock"},
    )
    assert response.status_code == 200
    data = response.json()
    assert len(data["embeddings"]) == 2
    assert len(data["embeddings"][0]) == 384
    assert data["model"] == "mock"
    assert data["dimensions"] == 384


def test_embed_empty():
    response = client.post("/embed", json={"texts": []})
    assert response.status_code == 200
    data = response.json()
    assert data["embeddings"] == []


def test_llm_generate():
    response = client.post(
        "/llm/generate",
        json={"prompt": "What is retrieval augmented generation?", "model": "mock"},
    )
    assert response.status_code == 200
    data = response.json()
    assert "Mock LLM response" in data["text"]
    assert data["model"] == "mock"
