#!/usr/bin/env bash
set -euo pipefail

patch=${1:?pass the verified release demo patch}
version=${OFFING_VERSION:?pass the exact stable Offing release version}
if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo 'Expected an exact stable release version.' >&2
  exit 2
fi
latest=$(gh api "repos/$GITHUB_REPOSITORY/releases/latest" --jq .tag_name)
if [[ "$latest" != "v$version" ]]; then
  echo "A different stable release is current."
  exit 0
fi
branch="automation/release-demos-v$version"
existing=$(gh pr list --base main --head "$branch" --state all --json url --jq '.[0].url // empty')
if [[ -n "$existing" ]]; then
  echo "A pull request already exists for $version ($existing)."
  exit 0
fi

git apply --index --include='docs/demos/*.gif' --include='docs/demos/*.mp4' --include='docs/demos/*.srt' \
  --include='docs/demos/manifest.json' --include='docs/assets/demos/*.gif' "$patch"
if git diff --cached --quiet; then
  echo "The published demo recordings are already current."
  exit 0
fi
title="chore(demos): record Offing v$version"
git_auth() {
  git -c 'credential.helper=!gh auth git-credential' "$@"
}
previous=$(git_auth ls-remote origin "refs/heads/$branch")
if [[ -n "$previous" ]]; then
  # A previous attempt can have pushed its recording before PR creation failed.
  git_auth fetch --no-tags origin "refs/heads/$branch"
  git diff --cached --exit-code FETCH_HEAD -- docs/demos/ docs/assets/demos/
else
  git config user.name 'github-actions[bot]'
  git config user.email '41898282+github-actions[bot]@users.noreply.github.com'
  git switch -c "$branch"
  git commit -m "$title"
  git_auth push origin "HEAD:refs/heads/$branch"
fi
body="$RUNNER_TEMP/release-demos-pr.md"
{
  printf '## What changed\n\nRebuilt the released demo recordings from the installed %s.\n\n' "\`@velella/offing@$version\`"
  printf '## Verification\n\n[Recording and manifest checks](%s/%s/actions/runs/%s) passed.\n' \
    "$GITHUB_SERVER_URL" "$GITHUB_REPOSITORY" "$GITHUB_RUN_ID"
} > "$body"
gh pr create --base main --head "$branch" --title "$title" --body-file "$body"
