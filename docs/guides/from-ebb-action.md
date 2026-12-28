---
title: Migrate the Ebb Action gate to Offing
description: Move end-of-life enforcement from the deprecated Ebb Action fail-on input to Offing.
permalink: /guides/from-ebb-action/
---

# Migrate the Ebb Action gate to Offing

Ebb's [CI migration notice](https://velella.sh/ebb/ci-surface-migration/#github-action-fail-on)
deprecates the Action's `fail-on` input. Keep Ebb for lifecycle queries or SBOM
enrichment as needed, and run Offing as the blocking step on the checked-out
repository or a JSON SBOM in the checkout:

```yaml
- name: Gate lifecycle deadlines
  uses: velella-sh/offing@v0.1.3
  with:
    sbom: image.cdx.json
    fail-on-severity: none
    fail-on-eol: true
```

Remove `sbom` to scan the checkout. Leave out `fail-within` to block only findings
with deadlines on or before today. The Action's independent severity gate is
`high` by default; `none` isolates the date-based gates in this example.

| Ebb Action | Offing Action |
| --- | --- |
| `fail-on: end-of-life` | `fail-on-eol: true` gates known deadlines on or before today. This is a date gate, so it does not promise identical coverage of Ebb statuses without dates. |
| `fail-on: scheduled` | The `fail-within` setting in `.offing.json` gates future deadlines in an explicit window. Add `fail-on-eol: true` to include ended deadlines. |
| Default `deprecated`, or another status threshold | No direct status-threshold mapping. Use `fail-on-severity` or a [lifecycle policy](https://velella.sh/offing/POLICY/) if it matches the intended enforcement. |
| `purls` or `file` with a PURL list | No direct Action input; supply a JSON SBOM with PURLs, or keep Ebb for PURL queries. |
| `sbom-output`, `as-of`, or `report` output | No direct mapping. Offing scans the SBOM and writes its own report (`report-path`); use CLI `--as-of` for a dated replay. |

For a repository-wide gate in pre-commit, install the published npm package in
a local hook's Node environment and use the equivalent CLI flags:

```yaml
repos:
  - repo: local
    hooks:
      - id: offing
        name: Offing lifecycle gate
        language: node
        additional_dependencies: ['@velella/offing@0.1.3']
        entry: offing scan . --fail-on none --fail-on-eol --fail-within 30 --format compact
        pass_filenames: false
        always_run: true
```

To gate an SBOM instead, replace `.` with `--sbom image.cdx.json` in `entry`.
See the [Action inputs](https://velella.sh/offing/GITHUB_ACTION/#inputs-and-outputs) and the [xeol migration](https://velella.sh/offing/guides/from-xeol/).
