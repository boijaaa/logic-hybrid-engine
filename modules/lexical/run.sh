#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
for tool in ghc rustc; do
  command -v "$tool" >/dev/null || { echo "Missing $tool. On Ubuntu: sudo apt install ghc rustc" >&2; exit 1; }
done
mkdir -p build results
ghc -O2 -Wall -outputdir build haskell/Main.hs -o build/think
rustc --edition=2021 -O rust/main.rs -o build/plot_io
build/plot_io data/plot.tsv build/think results/native_projections.tsv
