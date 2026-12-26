import { readFileSync, writeFileSync } from "node:fs";

const manifest: unknown = JSON.parse(readFileSync("package.json", "utf8"));
if (!manifest || typeof manifest !== "object" || !("version" in manifest) || typeof manifest.version !== "string") {
  throw new Error("Missing package version");
}
const { version } = manifest;
const semver = String.raw`\d+\.\d+\.\d+(?:-[\w.]+)?`;
const action = new RegExp(`(velella-sh/offing@v)${semver}`, "g");
const packagePin = new RegExp(`(@velella/offing@)${semver}`, "g");
const pins = {
  "README.md": [action],
  "docs/i18n/es/README.md": [action],
  "docs/i18n/fa/README.md": [action],
  "docs/i18n/ja/README.md": [action],
  "docs/i18n/pt/README.md": [action],
  "docs/i18n/zh/README.md": [action],
  "docs/playbooks/github.md": [action],
  "docs/GITHUB_ACTION.md": [action, new RegExp(`(<release-commit-sha> # v)${semver}`, "g")],
  "docs/INSTALL.md": [
    action,
    packagePin,
    new RegExp(`(ghcr.io/velella-sh/offing:)${semver}`, "g"),
    new RegExp(`(ghcr\\.io/velella-sh/offing/offing:)${semver}`, "g"),
  ],
  "integrations/devcontainer/offing/devcontainer-feature.json": [
    new RegExp(`("(?:version|default)": ")${semver}`, "g"),
  ],
  "docs/internal/DISTRIBUTION.md": [packagePin],
  "docs/GITLAB.md": [new RegExp(`(velella-sh/offing/offing@)${semver}`, "g")],
  "docs/STABILITY.md": [action, packagePin],
  "templates/offing.yml": [new RegExp(`(    version:\\n      description:[^\\n]+\\n      default: )${semver}`, "g")],
  "templates/workflows/offing.yml": [action],
  "templates/forgejo/offing.yml": [action],
  "docs/FORGEJO.md": [action],
  "templates/workflows/offing-prod-drift.yml": [packagePin],
  "integrations/bitbucket/bitbucket-pipelines.yml": [new RegExp(`(ghcr\\.io/velella-sh/offing:)${semver}`, "g")],
  "integrations/azure-pipelines/offing.yml": [
    new RegExp(`(  - name: version\\n    displayName: [^\\n]+\\n    type: string\\n    default: )${semver}`, "g"),
  ],
  "integrations/jenkins/Jenkinsfile": [new RegExp(`(ghcr\\.io/velella-sh/offing:)${semver}`, "g")],
  "docs/BITBUCKET.md": [new RegExp(`(ghcr\\.io/velella-sh/offing:)${semver}`, "g")],
  "docs/AZURE_PIPELINES.md": [new RegExp(`(ghcr\\.io/velella-sh/offing:)${semver}`, "g")],
  "docs/JENKINS.md": [new RegExp(`(ghcr\\.io/velella-sh/offing:)${semver}`, "g")],
  "docs/INTEGRATIONS.md": [
    action,
    packagePin,
    new RegExp(`(velella-sh/offing/offing@)${semver}`, "g"),
    new RegExp(`(ghcr\\.io/velella-sh/offing:)${semver}`, "g"),
  ],
};

const mode = process.argv[2];
if (mode !== "--write" && mode !== "--check") throw new Error("Usage: node tools/release-pins.ts --write|--check");
for (const [file, patterns] of Object.entries(pins)) {
  const original = readFileSync(file, "utf8");
  let updated = original;
  for (const pattern of patterns) {
    if (!updated.match(pattern)) throw new Error(`Expected a release pin in ${file}: ${pattern}`);
    updated = updated.replace(pattern, (_, prefix: string) => `${prefix}${version}`);
  }
  if (original === updated) continue;
  if (mode === "--write") {
    writeFileSync(file, updated);
  } else {
    console.error(`${file}: stale release pin; run npm run release:pins`);
    process.exitCode = 1;
  }
}
