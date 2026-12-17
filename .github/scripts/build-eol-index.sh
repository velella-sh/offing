#!/usr/bin/env bash
set -euo pipefail

# Only consume artifacts from completed Corpus runs on this repository's main. A complete
# scan may publish index evidence even when its reviewed accuracy expectations drifted.
# Scheduled record-only and manually dispatched affected runs do not upload index evidence.
recent_runs() {
  gh run list --repo "$GITHUB_REPOSITORY" --workflow corpus.yml --branch main --status completed --event "$1" --limit 30 \
    --json databaseId,createdAt,conclusion --jq '.[] | select(.conclusion == "success" or .conclusion == "failure") | [.createdAt, .databaseId] | @tsv'
}
scheduled=$(recent_runs schedule)
dispatched=$(recent_runs workflow_dispatch)
runs=$(printf '%s\n' "$scheduled" "$dispatched" | sort -r | cut -f2)
for run in $runs; do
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
