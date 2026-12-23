#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$PROJECT_DIR"

echo "Building felino (release)..."
cargo build --release

mkdir -p "$HOME/.local/bin"
cp "$PROJECT_DIR/target/release/felino" "$HOME/.local/bin/felino"
chmod +x "$HOME/.local/bin/felino"

echo "Installed: $HOME/.local/bin/felino"
echo "Make sure $HOME/.local/bin is in PATH."
