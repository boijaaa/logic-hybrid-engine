#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
for module in lexical provenance composition analogy selection; do
  mkdir -p "modules/$module/results"
  python3 "modules/$module/tests/reference.py"
done
(
  cd modules/prospective
  python3 tests/freeze.py --verify
  python3 tests/grade.py synthetic_answers.tsv
)
