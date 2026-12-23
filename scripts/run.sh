#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$PROJECT_DIR"

if [ ! -x "$PROJECT_DIR/target/release/felino" ]; then
  echo "Building felino (release)..."
  cargo build --release
fi

exec "$PROJECT_DIR/target/release/felino" "$@"
