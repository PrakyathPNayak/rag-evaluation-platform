def generate(prompt: str, model: str = "mock") -> str:
    """Generate a response for the given prompt.

    Currently returns a mock response. Replace with a real LLM
    (e.g. OpenAI, local model) for production.
    """
    return f"Mock LLM response for prompt: {prompt[:50]}..."
