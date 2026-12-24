#!/usr/bin/env bash
# Pushes the Dev Container feature to <repository>, for example ghcr.io/velella-sh/offing/offing.
# Not `devcontainer features publish`: it also pushes collection metadata to <namespace>:latest, and
# here that is ghcr.io/velella-sh/offing:latest, the CLI's container image.
set -euo pipefail

repository="$1"
feature=integrations/devcontainer/offing
oras=ghcr.io/oras-project/oras:v1.3.0@sha256:6ce045ce069a89934d6666b8b49f9c4c0145201bd6de6dbe2aee267814c55468

version="$(node -p "require('./$feature/devcontainer-feature.json').version")"
tags="$version"
if [[ "$version" != *-* ]]; then tags="$version,${version%.*},${version%%.*},latest"; fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
tar -C "$feature" -cf "$work/devcontainer-feature-offing.tgz" .
printf '{}' > "$work/config.json"
# The CLI reads `dependsOn` from this manifest annotation, so it carries the whole metadata file.
node -e '
  const fs = require("node:fs");
  const [feature, target] = process.argv.slice(1);
  const metadata = JSON.stringify(JSON.parse(fs.readFileSync(`${feature}/devcontainer-feature.json`, "utf8")));
  fs.writeFileSync(target, JSON.stringify({ $manifest: {
    "dev.containers.metadata": metadata,
    "com.github.package.type": "devcontainer_feature",
    "org.opencontainers.image.source": "https://github.com/velella-sh/offing",
  } }));
' "$feature" "$work/annotations.json"

login=()
if [[ -n "${GITHUB_TOKEN:-}" ]]; then login=(--username "${GITHUB_ACTOR:-token}" --password-stdin); fi
# ORAS_FLAGS is for a local test registry (--plain-http).
# shellcheck disable=SC2086
printf '%s' "${GITHUB_TOKEN:-}" | docker run --rm -i -v "$work:/workspace" "$oras" push \
  ${login[@]+"${login[@]}"} ${ORAS_FLAGS:-} \
  --config config.json:application/vnd.devcontainers \
  --annotation-file annotations.json \
  "$repository:$tags" \
  devcontainer-feature-offing.tgz:application/vnd.devcontainers.layer.v1+tar
