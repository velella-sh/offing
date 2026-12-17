---
title: Migrate from xeol to Offing
description: Scan JSON SBOMs with Offing and translate xeol's lifecycle gates and reporting flags.
permalink: /guides/from-xeol/
---

# Migrate from xeol to Offing

Generate a JSON SBOM with Syft, then scan it with Offing. To block both ended
and upcoming deadlines, enable both gates:

```sh
syft <image> -o cyclonedx-json > image.cdx.json
offing scan --sbom image.cdx.json --fail-on-eol --fail-within 30 --format json > lifecycle.json
```

`--fail-on-eol` includes deadlines on or before the current UTC date.
`--fail-within` includes future deadlines up to and including the specified
number of days (0–3650). The gates exit 1 on a violation and still write the
report. Undated findings do not trigger these gates. Offing and xeol use
different lifecycle data and matching rules; compare reports before enforcing
the new gate in CI.

| xeol | Offing |
| --- | --- |
| `xeol sbom:./sbom.json` | `offing scan --sbom ./sbom.json`; use `--sbom -` for stdin. |
| `xeol <image>` or an image archive | Generate a JSON SBOM with Syft before running Offing. |
| `--fail-on-eol-found` with xeol's default 30-day lookahead | `--fail-on-eol --fail-within 30`; change `30` to match your existing window. |
| `--lookahead 2w` without gating | `--min-support-days 14` raises severity for findings in the window without adding a gate. It does not filter the report. |
| `-o json` or `-o sarif` | `--format json` or `--format sarif`; Offing's JSON has its own schema. |
| `--scope all-layers` | Unsupported by Offing; set the inventory scope in Syft. |
| `att:` and `--key` | Unsupported by the scan; verify the attestation separately and pass the extracted JSON SBOM. |
| `xeol db` and `XEOL_DB_AUTO_UPDATE` | Unsupported; use `offing data status` or run `offing data update` separately. |

Use the same flags in the container. Mount the directory containing the SBOM
read-only:

```sh
docker run --rm -v "$PWD:/workspace:ro" ghcr.io/velella-sh/offing:0.1.3 \
  scan --sbom image.cdx.json --fail-on-eol --fail-within 30 --format json > lifecycle.json
```

See [Scan an SBOM](https://velella.sh/offing/SBOM_SCAN/) for supported formats and [the Ebb Action
migration](https://velella.sh/offing/guides/from-ebb-action/) for GitHub Actions and pre-commit examples.
