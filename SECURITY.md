# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

If you discover a security vulnerability, please report it responsibly:

1. **Do not** open a public GitHub issue
2. Email the maintainers with details of the vulnerability
3. Include steps to reproduce if possible
4. Allow reasonable time for a fix before public disclosure

## Security Considerations

### CORS

The server restricts CORS to `http://localhost:3000` in development. For production
deployments, configure the allowed origin to match your frontend domain.

### Database

SQLite is used for lightweight persistence. For production use:

- Ensure the database file has appropriate filesystem permissions
- Consider enabling WAL mode for concurrent read performance
- Back up the database file regularly

### Input Validation

All user inputs are validated:

- Name fields: 1–256 characters
- Content fields: 1 byte to 1 MB
- Numeric parameters: bounded ranges (e.g., chunk_size 1–10000)

### Dependencies

Run `cargo audit` periodically to check for known vulnerabilities in dependencies.
