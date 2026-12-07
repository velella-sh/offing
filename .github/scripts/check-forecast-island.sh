#!/usr/bin/env bash
set -euo pipefail

output=dist/forecast-island
mkdir -p "$output"
printf '%s' 'github/example/project' > "$output/repository.txt"

# Test the same module and asset layout that the documentation build publishes.
.github/site-tools/node_modules/.bin/mizzen tool check docs/forecast/tool.ts \
  --data "${1:-docs}" \
  --input file=tests/fixtures/forecast-web/package-lock-v2.json \
  --input paste=tests/fixtures/forecast-web/requirements.txt.fixture \
  --input paste=tests/fixtures/forecast-web/pyproject.toml.fixture \
  --input file=examples/workflows/forecast.yml \
  --input url="$output/repository.txt" \
  --format json | tee "$output/report.json"

jq -e '
  .ok and .contractVersion == 1 and (.runs | length == 5) and
  (.runs[:4] | all(.status == "ok" and .records > 0)) and
  (.runs[4] | .status == "error" and .records == 0 and
    .message == "Approve access to GitHub before running a repository forecast.")
' "$output/report.json"
