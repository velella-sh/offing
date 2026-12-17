#!/usr/bin/env bash
set -euo pipefail

# Only consume artifacts belonging to completed, successful Corpus runs on this repository's main.
# Scheduled record-only and manually dispatched affected runs do not upload index evidence.
for run in $(gh run list --repo "$GITHUB_REPOSITORY" --workflow corpus.yml --branch main --status success --limit 30 \
  --json databaseId,event --jq '.[] | select(.event == "schedule" or .event == "workflow_dispatch") | .databaseId'); do
  artifact=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$run/artifacts?name=eol-index-evidence" \
    --jq '.artifacts[] | select(.expired == false) | .id')
  if [ -z "$artifact" ]; then continue; fi
  evidence=$(mktemp -d "$RUNNER_TEMP/eol-index.XXXXXX")
  gh run download "$run" --repo "$GITHUB_REPOSITORY" --name eol-index-evidence --dir "$evidence"
  source=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$run")
  jq -e --argjson source "$source" '
    $source.head_repository.id == $source.repository.id and
    $source.head_branch == "main" and
    .runId == ($source.id | tostring) and .offingCommit == $source.head_sha
  ' "$evidence/eol-index-pin.json" >/dev/null
  node dist/tools/eol-index.js build "$evidence/corpus-result.json" "$evidence/eol-index-pin.json" docs
  printf 'EOL index source: https://github.com/%s/actions/runs/%s/artifacts/%s\n' "$GITHUB_REPOSITORY" "$run" "$artifact" >> "$GITHUB_STEP_SUMMARY"
  exit 0
done
echo 'No retained EOL index evidence is available yet.' >> "$GITHUB_STEP_SUMMARY"
