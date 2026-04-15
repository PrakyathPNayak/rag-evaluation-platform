from pydantic import BaseModel, Field


class EmbedRequest(BaseModel):
    texts: list[str]
    model: str = "mock"


class EmbedResponse(BaseModel):
    embeddings: list[list[float]]
    model: str
    dimensions: int


class GenerateRequest(BaseModel):
    prompt: str
    model: str = "mock"
    max_tokens: int = 256


class GenerateResponse(BaseModel):
    text: str
    model: str


class HealthResponse(BaseModel):
    status: str = "ok"
