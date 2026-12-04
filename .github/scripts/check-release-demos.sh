#!/usr/bin/env bash
set -euo pipefail

propose="$PWD/.github/scripts/propose-release-demos.sh"
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
export GIT_AUTHOR_NAME='Release Demos fixture' GIT_AUTHOR_EMAIL=fixture@example.invalid
export GIT_COMMITTER_NAME="$GIT_AUTHOR_NAME" GIT_COMMITTER_EMAIL="$GIT_AUTHOR_EMAIL"
export GITHUB_RUN_ID=77 GITHUB_SERVER_URL=https://example.invalid GITHUB_REPOSITORY=fixture/release-demos
export RUNNER_TEMP="$scratch" PR_TRACE="$scratch/pr"
export OFFING_VERSION=0.1.1 PUBLISHED_TAG=v0.1.1
branch=automation/release-demos-v0.1.1

mkdir "$scratch/bin"
cat > "$scratch/bin/gh" <<'GH'
#!/usr/bin/env bash
set -euo pipefail
case "$1 $2" in
  'api repos/fixture/release-demos/releases/latest') printf '%s\n' "$PUBLISHED_TAG" ;;
  'pr list') if [[ -s "$PR_TRACE" ]]; then cat "$PR_TRACE"; fi ;;
  'pr create')
    [[ ! -e "$PR_TRACE" && $3 == --base && $4 == main && $5 == --head && $6 == automation/release-demos-v0.1.1 ]]
    [[ $9 == --body-file ]]
    git ls-remote --exit-code origin "refs/heads/$6" >/dev/null
    grep -F 'https://example.invalid/fixture/release-demos/actions/runs/77' "${10}"
    printf '%s\n' 'https://example.invalid/fixture/release-demos/pull/1' > "$PR_TRACE"
    ;;
  *) exit 2 ;;
esac
GH
chmod u+x "$scratch/bin/gh"
export PATH="$scratch/bin:$PATH"

git init -q --bare "$scratch/remote.git"
git init -q -b main "$scratch/consumer"
cd "$scratch/consumer"
git remote add origin "$scratch/remote.git"
mkdir -p docs/demos docs/assets/demos
printf 'old\0' > docs/demos/forecast.gif
printf 'old\0' > docs/assets/demos/forecast.gif
printf '{"offingVersion":"0.1.0"}\n' > docs/demos/manifest.json
printf 'Unrelated\n' > README.md
git add .
git commit -qm 'Previous recordings'
git push -q origin main
main=$(git rev-parse HEAD)

printf 'fresh\0' > docs/demos/forecast.gif
printf 'fresh\0' > docs/assets/demos/forecast.gif
printf '{"offingVersion":"0.1.1"}\n' > docs/demos/manifest.json
printf 'Unrelated edit\n' > README.md
patch="$scratch/change.patch"
git diff --binary > "$patch"
git restore .

PUBLISHED_TAG=v0.1.2 bash "$propose" "$patch"
[[ ! -e "$PR_TRACE" && -z "$(git status --porcelain)" ]]
bash "$propose" "$patch"
[[ -s "$PR_TRACE" ]]
branch_commit=$(git --git-dir="$scratch/remote.git" rev-parse "refs/heads/$branch")
[[ $(git --git-dir="$scratch/remote.git" rev-parse refs/heads/main) == "$main" ]]
[[ $(git diff-tree --no-commit-id --name-only -r "$branch_commit") == "$(printf '%s\n' \
  docs/assets/demos/forecast.gif docs/demos/forecast.gif docs/demos/manifest.json)" ]]
cmp docs/demos/forecast.gif docs/assets/demos/forecast.gif
[[ $(cat README.md) == Unrelated ]]
git switch -q main

# Same notification and a PR-creation retry must reuse the branch.
bash "$propose" "$patch"
[[ -z "$(git status --porcelain)" ]]
rm "$PR_TRACE"
bash "$propose" "$patch"
[[ -s "$PR_TRACE" && $(git --git-dir="$scratch/remote.git" rev-parse "refs/heads/$branch") == "$branch_commit" ]]
echo 'acc-demo-tapes: one review request, exact binary recordings, current-release gating, and retry verified.'
