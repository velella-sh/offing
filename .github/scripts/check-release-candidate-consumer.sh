#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 1 || ! -f $1 ]]; then
  echo 'Pass the one packed Offing candidate tarball.' >&2
  exit 1
fi

tarball=$1
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
export OFFING_DATA_VERSION=bundled OFFING_DATA_DIR="$scratch/data"

install_dir="$scratch/install"
node dist/tools/prepare-package-smoke.js "$tarball" "$install_dir"
(
  cd "$install_dir"
  npm ci --offline --omit=dev --ignore-scripts --no-fund --no-audit
)

package="$install_dir/node_modules/@velella/offing"
manifest=dist/src/release-manifest.json
if [[ ! -s $manifest ]] || ! cmp -s "$manifest" "$package/$manifest"; then
  echo 'The installed release manifest is missing or differs from the prepack manifest.' >&2
  exit 1
fi

node --input-type=module - "$package" <<'JS'
import assert from "node:assert/strict";
import { verifyReleaseManifest } from "./dist/src/release-manifest.js";
const verification = await verifyReleaseManifest(process.argv[2]);
assert.ok(verification, "The installed candidate needs a release manifest.");
assert.deepEqual(verification.problems, [], "The installed files must match the release manifest.");
console.log(`Verified ${verification.manifest.files.length} installed files against the release manifest.`);
JS

bin="$install_dir/node_modules/.bin/offing"
expected_version=$(node -p "require('./package.json').version")
test "$("$bin" --version)" = "$expected_version"
mkdir "$scratch/fixture"
cp tests/fixtures/smoke/package.json.fixture "$scratch/fixture/package.json"
node .github/scripts/smoke.mjs "$scratch/fixture" -- "$bin"
printf 'Verified @velella/offing@%s from %s\n' "$expected_version" "$(git rev-parse HEAD)"
sha256sum -- "$tarball"
