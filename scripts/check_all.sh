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
cd python-sidecar && python3 -m pytest tests/ -v

echo "All checks passed!"
