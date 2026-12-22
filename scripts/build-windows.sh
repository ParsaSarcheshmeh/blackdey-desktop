#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -d /usr/lib/llvm-19/bin ]; then
  export PATH="/usr/lib/llvm-19/bin:$PATH"
fi
cargo xwin build --release --target x86_64-pc-windows-msvc -p blackdey-desktop
mkdir -p dist
cp target/x86_64-pc-windows-msvc/release/blackdey-desktop.exe dist/blackdey-desktop-windows-x86_64.exe
echo "Built dist/blackdey-desktop-windows-x86_64.exe"
