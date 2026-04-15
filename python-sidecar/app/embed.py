import numpy as np

EMBEDDING_DIM = 384


def embed_texts(texts: list[str], model: str = "mock") -> list[list[float]]:
    """Generate embeddings for a batch of texts.

    Currently returns mock random embeddings. Replace with a real
    embedding model (e.g. sentence-transformers) for production.
    """
    return [np.random.randn(EMBEDDING_DIM).tolist() for _ in texts]
