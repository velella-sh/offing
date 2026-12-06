#!/usr/bin/env bash
set -euo pipefail

results=benchmarks/autopilot-evals/results/
branch="automation/autopilot-evals-${GITHUB_RUN_ID}"
if [[ -z "$(git status --porcelain -- "$results")" ]]; then exit 0; fi
if gh pr view "$branch" --json number >/dev/null 2>&1; then exit 0; fi
gh auth setup-git
if ! git ls-remote --exit-code --heads origin "refs/heads/$branch" >/dev/null; then
  git switch -c "$branch"
  git add -- "$results"
  git -c user.name='github-actions[bot]' -c user.email='41898282+github-actions[bot]@users.noreply.github.com' commit -m 'test: refresh Autopilot evaluation results'
  git push origin "HEAD:refs/heads/$branch"
fi
printf 'Review the Autopilot evaluation outcomes and raw evidence from %s/%s/actions/runs/%s.\n\nThe independent recheck in `results/review.json` recalculated every headline value from the stored rows. The results update only after this pull request is reviewed and merged.\n' \
  "$GITHUB_SERVER_URL" "$GITHUB_REPOSITORY" "$GITHUB_RUN_ID" > "$RUNNER_TEMP/autopilot-evals-pr.md"
gh pr create --base main --head "$branch" --title 'test: refresh Autopilot evaluation results' --body-file "$RUNNER_TEMP/autopilot-evals-pr.md"
