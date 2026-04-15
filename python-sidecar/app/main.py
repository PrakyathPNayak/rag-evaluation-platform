from fastapi import FastAPI

from .embed import EMBEDDING_DIM, embed_texts
from .llm import generate
from .models import (
    EmbedRequest,
    EmbedResponse,
    GenerateRequest,
    GenerateResponse,
    HealthResponse,
)

app = FastAPI(title="RAG Evaluation Python Sidecar", version="0.1.0")


@app.get("/health", response_model=HealthResponse)
async def health():
    return HealthResponse(status="ok")


@app.post("/embed", response_model=EmbedResponse)
async def embed(req: EmbedRequest):
    embeddings = embed_texts(req.texts, model=req.model)
    return EmbedResponse(
        embeddings=embeddings,
        model=req.model,
        dimensions=EMBEDDING_DIM,
    )


@app.post("/llm/generate", response_model=GenerateResponse)
async def llm_generate(req: GenerateRequest):
    text = generate(req.prompt, model=req.model)
    return GenerateResponse(text=text, model=req.model)
