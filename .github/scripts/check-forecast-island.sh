#!/usr/bin/env bash
set -euo pipefail

output=dist/forecast-island
mkdir -p "$output"
# Bundle the browser dependency graph. Mizzen's scanner mistakes YAML's
# document() parser method for the DOM and can misread imports after whitespace minification.
node_modules/.bin/esbuild src/forecast-tool.ts \
  --bundle --platform=browser --target=es2022 --format=esm \
  --minify-identifiers --mangle-props='^document$' --outfile="$output/tool.js"
printf '%s' 'github/example/project' > "$output/repository.txt"

.github/site-tools/node_modules/.bin/mizzen tool check "$output/tool.js" \
  --data "${1:-dist/forecast-web}" \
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
