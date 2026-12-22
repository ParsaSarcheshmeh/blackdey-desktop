#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo test --workspace
cargo build --release -p blackdey-desktop
mkdir -p dist
cp target/release/blackdey-desktop dist/blackdey-desktop-linux-x86_64
echo "Built dist/blackdey-desktop-linux-x86_64"
