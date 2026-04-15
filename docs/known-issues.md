# Known Issues and Limitations

## Current Limitations

### Mock Embeddings Only

The evaluation pipeline currently uses deterministic mock embeddings (character-frequency
vectors). This means retrieval results do not reflect semantic similarity. To get
meaningful evaluation results, integrate with the Python sidecar's embedding endpoint
or a real embedding model.

### Single-Threaded SQLite

The database uses `Arc<Mutex<Connection>>` which serializes all database access. This
is adequate for moderate concurrency but will become a bottleneck under heavy load.
For production use, consider:

- Using SQLite WAL mode
- Connection pooling (e.g., `r2d2-sqlite`)
- Migrating to PostgreSQL

### No Pagination

List endpoints return all results without pagination. For large datasets this may
cause performance issues.

### No Authentication

The API has no authentication or authorization. All endpoints are publicly accessible.
Add an auth layer before deploying to production.

### CORS Development-Only

CORS is restricted to `http://localhost:3000`. Update the allowed origin for production
deployments.

### No Streaming Evaluation

Evaluation runs execute synchronously in the request handler. For large datasets,
this may cause HTTP timeouts. A future improvement would be to run evaluations
asynchronously and poll for status.

## Planned Improvements

- Real embedding integration via Python sidecar
- Async evaluation with progress reporting
- Sentence-based chunking option in evaluation configs
- Pagination for list endpoints
- API authentication
- Configurable CORS origins
