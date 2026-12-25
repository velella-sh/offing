# Slipway site stack (Offing)

You are editing a Jekyll site that builds for GitHub Pages, often with the Slipway theme. Follow this loop so dependency lifecycle is checked before it lands.

## Before adding a dependency

Before you add or upgrade a **gem**, **npm package**, **GitHub Action**, or **runtime pin**, check it with Ebb:

```bash
npx @velella/ebb check <purl>
```

Examples:

```bash
npx @velella/ebb check pkg:rubygems/jekyll@4.3.4
npx @velella/ebb check pkg:github/actions/configure-pages@v5
```

- If the status is `affected`, do not add the dependency silently. Prefer the replacement Ebb names and show the user the evidence links.
- `no-data` is not a safety claim — it only means Ebb has no rule for that package.

Do not use Offing to audit CVEs or to bump packages the project already uses without a lifecycle reason.

## While editing the repository

When the task touches manifests, lockfiles, or `.github/workflows/`, run a repository scan before you finish:

```bash
npx @velella/offing scan . --fail-on high
```

Fix or escalate any `high` or `critical` finding you introduced. Respect `.offing.json` ignore paths (`_site/`, `vendor/`, and similar generated output).
