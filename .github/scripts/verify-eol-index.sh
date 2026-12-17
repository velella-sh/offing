#!/usr/bin/env bash
set -euo pipefail

site=$1
host=${2:-}
snapshot="$site/eol-index/snapshot.json"
test -s "$site/eol-index/index.html"
if [ ! -f "$snapshot" ]; then
  grep -Fq 'No verified corpus snapshot has been published yet.' "$site/eol-index/index.html"
  exit 0
fi

# Exercise a nonzero badge when one exists; verify every row's contribution to the total.
jq -e '.repositoryCount == (.repositories | length) and .findingCount == ([.repositories[].findingCount] | add)' "$snapshot" >/dev/null
page=$(jq -er '(.repositories | map(select(.findingCount > 0)) | first) // .repositories[0] | .page' "$snapshot")
relative=${page#/offing/}
count=$(jq -er --arg page "$page" '.repositories[] | select(.page == $page) | .findingCount' "$snapshot")
total=$(jq -er .findingCount "$snapshot")
grep -Fq "Reported lifecycle findings: <strong>$total</strong>" "$site/eol-index/index.html"
grep -Fq "Reported lifecycle findings: <strong>$count</strong>" "$site/${relative}index.html"
grep -Fq '<title>offing:' "$site/${relative}badge.svg"

if [ -n "$host" ]; then
  public=$(mktemp -d)
  digest=$(jq -er .reportSha256 "$snapshot")
  for file in eol-index/snapshot.json eol-index/index.html "${relative}index.html" "${relative}badge.svg"; do
    curl --fail --silent --show-error --max-time 20 --retry 5 --retry-all-errors \
      "$host/offing/${file%index.html}?snapshot=$digest" -o "$public/response"
    case "$file" in
      eol-index/index.html) grep -Fq "Reported lifecycle findings: <strong>$total</strong>" "$public/response" ;;
      */index.html) grep -Fq "Reported lifecycle findings: <strong>$count</strong>" "$public/response" ;;
      *) cmp "$public/response" "$site/$file" ;;
    esac
  done
fi
jq -r --arg page "$page" '"EOL index: \(.repositoryCount) repositories, \(.findingCount) findings, Ebb \(.ebbVersion); \(.evidence); SHA-256 \(.reportSha256); checked \($page)badge.svg"' "$snapshot" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
