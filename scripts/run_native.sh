#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
for module in lexical provenance composition analogy selection prospective; do
  bash "modules/$module/run.sh"
done
bash scripts/test_reference.sh
