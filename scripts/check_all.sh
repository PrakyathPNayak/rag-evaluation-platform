#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

echo "=== Rust format check ==="
. "$HOME/.cargo/env"
cargo fmt --all -- --check

echo "=== Rust clippy ==="
cargo clippy --workspace -- -D warnings

echo "=== Rust tests ==="
cargo test --workspace

echo "=== Python tests ==="
if command -v python3 &> /dev/null && [ -d "python-sidecar" ]; then
    cd python-sidecar && python3 -m pytest tests/ -v && cd ..
else
    echo "Skipping Python tests (python3 not found or python-sidecar missing)"
fi

echo "All checks passed!"
