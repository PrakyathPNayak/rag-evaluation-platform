# Contributing to RAG Evaluation Platform

Thank you for your interest in contributing! This guide will help you get started.

## Development Setup

### Prerequisites

- Rust 1.75+ and Cargo
- Python 3.10+
- Git

### Getting Started

```bash
git clone https://github.com/PrakyathPNayak/rag-evaluation-platform.git
cd rag-evaluation-platform

# Rust server
cd server && cargo build && cd ..

# Python sidecar
cd python-sidecar && pip install -e .[dev] && cd ..
```

### Running Tests

```bash
# All checks (format, lint, test)
./scripts/check_all.sh

# Rust only
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --all -- --check

# Python only
cd python-sidecar && pytest tests/ -v
```

## How to Contribute

### Reporting Issues

- Use the GitHub issue tracker
- Include steps to reproduce the bug
- Include expected vs. actual behavior
- Mention your OS and Rust/Python versions

### Submitting Pull Requests

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make your changes
4. Ensure all tests pass: `./scripts/check_all.sh`
5. Commit with a descriptive message
6. Push and open a pull request

### Code Style

- **Rust**: Follow `rustfmt` defaults; `cargo fmt` before committing
- **Python**: Follow PEP 8
- Add doc comments for all public items
- Write tests for new functionality

### Commit Messages

Use clear, descriptive commit messages:

```
Add NDCG metric computation with tests

Implement normalized discounted cumulative gain using the TREC-style
DCG formulation (rel_i / log2(rank+1)). Includes unit tests for
perfect, partial, and empty rankings.
```

## Architecture

See [docs/architecture.md](docs/architecture.md) for an overview of the system design.

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
