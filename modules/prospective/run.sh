#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
python3 tests/freeze.py --verify
for tool in ghc rustc; do command -v "$tool" >/dev/null || { echo "Missing $tool" >&2; exit 1; }; done
mkdir -p build results
ghc -O2 -Wall -outputdir build haskell/Main.hs -o build/think
rustc --edition=2021 -O rust/main.rs -o build/engine
build/engine data build/think results
