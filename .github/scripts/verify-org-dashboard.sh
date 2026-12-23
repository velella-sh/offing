#!/usr/bin/env bash
# Checks the organization dashboard against the Fleet JSON of the same run, and the public copy against both.
set -euo pipefail

fleet=$1
dashboard=$2
url=${3:-}

jq -e --slurpfile fleet "$fleet" '
  $fleet[0] as $f
  | .today == $f.forecastAsOf
  and .dataVersion == $f.dataVersion
  and .summary.findings == $f.findings
  and .summary.repositories == ($f.repositoryStatus | length)
  and ([.repositories[] | [.repository, .status]] == [$f.repositoryStatus[] | [.name, .status]])
  and ([.repositories[] | select(.findings != null and .findings > 0) | [.repository, .findings]] | sort)
    == ([$f.byRepository[] | select(.findings > 0) | [.name, .findings]] | sort)
  and ([.deadlines[] | [.deadline, .findings, .repositories]]
    == [$f.deadlines[] | [.deadline, .findings, (.repositories | length)]])
' "$dashboard" >/dev/null

if [ -n "$url" ]; then
  public=$(mktemp)
  # The query avoids the CDN copy of the previous deployment.
  curl --fail --silent --show-error --max-time 20 --retry 5 --retry-all-errors "$url?run=$(date +%s)" -o "$public"
  cmp "$dashboard" "$public"
fi
echo "Organization dashboard matches the Fleet JSON of this run."
