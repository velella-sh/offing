---
title: Launch readiness
description: Read evidence about public pages, release checks, adoption, and open issues before deciding whether to launch.
---

# Launch readiness

The launch decision stays with the owner. The report records observations and their sources. It has no effect on release gates or publication.

| Check | Green | Amber | Red |
| --- | --- | --- | --- |
| Public pages | Every URL in the deployed sitemap returns HTTP 200 and the title in the corresponding Pages build. | Site inventory, a built title, or a live response is unavailable. | A page returns another HTTP status or a different title. |
| Release demos | The recorded release matches the published version and the inventory verifies. | The release or its manifest is unavailable. | A version, inventory entry, or recorded digest differs. |
| Cold install | First output takes under 20 seconds on Windows and under 10 seconds on Linux and macOS, for every supported Node.js version. | The clean-runner matrix is incomplete. | A required pair fails or misses its budget. |
| Documentation and README | Complete launch documentation and README evidence passes. | Evidence is missing, belongs to a prior revision, or covers only scoped checks. | A required step fails on the checked revision. |
| Adoption | Stars, forks, dependents, npm downloads, and public workflow usage have recorded values. | One or more values are unavailable. | No minimum applies. |
| Scorecard | The recorded score is at least 6.0. | The relevant result is unavailable. | The score is below 6.0. |
| npm provenance | Provenance verifies for the released npm package. | Verification evidence is unavailable. | Verification fails. |
| Release attestation | The published release attestation verifies. | Verification evidence is unavailable. | Verification fails. |
| Open P0 bugs | Zero open issues carry both `bug` and `priority: P0`. | The repository-wide count is unavailable. | At least one open issue carries both labels. |
| Open milestone issues | The selected milestone has zero open issues. | Open issues remain or the count is unavailable. | No issue-count limit applies. |

## Generate the report

Run from a checkout with Git and Node.js 22 or newer. Supply the GitHub milestone number from its URL. Milestone #1 tracks Offing 0.1.2.

```sh
npm run launch-readiness -- --milestone 1
```

The command writes a Markdown and JSON report dated in UTC under `metrics/launch-readiness/`. Pass `--out <directory>` to write elsewhere. The issue counts query public GitHub data and exclude pull requests. Adoption reads the latest eligible weekly snapshot through the report date and links to the checked-out commit. Each measure displays the recorded count, including zero, or `unavailable`. The download count includes the recorded date range when present. The report labels the optional npm search count as `npm dependents` and can still read the older `github.dependents` field. [Weekly snapshot sources](../../metrics/README.md)

Supply the extracted `docs-site` artifact from the Pages run that deployed the site, with its run ID. Extract it on a case-sensitive filesystem so paths such as `DETECTORS/` and `detectors/` remain distinct. [Pages runs](https://github.com/velella-sh/offing/actions/workflows/pages.yml)

```sh
npm run launch-readiness -- --milestone 1 --site-dir /path/to/docs-site --site-run RUN_ID
```

The check compares the artifact sitemap with the public sitemap, then checks the HTTP status and built title for every listed page. Both inputs must describe the same inventory. GET requests stay under the public Offing site, stop at redirects, and retry a transient gateway error once. The Markdown and JSON link to the sitemap, Pages build, and individual page discrepancies.

The release checks default to the latest published GitHub release. Pass `--version` with the exact version for a different published release. Scorecard compares its published repository score's commit to the release tag. The npm provenance and lifecycle attestation rows use the verification steps in the completed tag-push [Release run](https://github.com/velella-sh/offing/actions/workflows/release.yml). A skipped or missing verification is amber. Release demos use the [demo inventory](../demos/manifest.json) at the checked-out commit and the version from the published GitHub release. The report links affected media or its source directory when the version, inventory or bytes differ. The gallery records historical and candidate-only files with their separate provenance.

Documentation reads the packed command step `acc-launch-docs` from [Package Smoke](https://github.com/velella-sh/offing/actions/workflows/package-smoke.yml) and the built link step from [docs doctor](https://github.com/velella-sh/offing/actions/workflows/docs-doctor.yml). It prefers completed runs for the checked-out commit. An earlier revision or a pull request check can provide prior evidence. Cancelled or skipped steps cannot confirm a result. A scoped pass leaves the row amber while the [README rendering check](https://github.com/velella-sh/offing/issues/301) is outstanding. A failure on the checked revision is red. The report links each observed step or its workflow when no result is available.

To include cold-install timings, download the per-runner artifacts from [First minute](https://github.com/velella-sh/offing/actions/workflows/first-minute.yml). Put each run's artifact directories in a subdirectory named `YYYY-MM-DD--RUN_ID`, using the workflow's UTC run date. Pass the parent directory to `--timing-dir`. The report uses the latest run through the report date and up to 14 days old with observations for the exact published npm version. It shows npm reify and first forecast times separately and applies the same per-platform budget as the gate. Candidate tarballs and expired or absent measurements leave missing evidence amber.

## Read the workflow report

[Launch readiness](https://github.com/velella-sh/offing/actions/workflows/launch-readiness.yml) runs Mondays at 08:41 UTC and after a release is published. Releases created by the repository token are picked up after the tagged Release run completes. The workflow links both report formats as an Actions artifact and refreshes one automation-owned pinned issue. Set the repository variable `OFFING_LAUNCH_READINESS_MILESTONE` to use a milestone other than #1. The issue and workflow have no effect on release publication or the owner's decision.

## Acceptance evidence

The read-only `acc-launch-readiness` run on `000eb733` generated both report formats for published release `v0.1.1`. The report linked a packed launch commands pass on the prior revision `4a7f627c` and a built launch links pass on the checked revision. The focused replay tests also cover unavailable and failed steps. [Acceptance run](https://github.com/velella-sh/offing/actions/runs/47521263264) · [Packed launch commands](https://github.com/velella-sh/offing/actions/runs/47517214529/job/145665349187#step:7:1) · [Built launch links](https://github.com/velella-sh/offing/actions/runs/47520773784/job/145676421783#step:10:1)

The first weekly run archived both report formats and created the pinned report. A repeat production update and the first post-release run still need confirmation. The epic's clean-consumer acceptance calls for published release `v0.1.2`. [Weekly run](https://github.com/velella-sh/offing/actions/runs/46519170143) · [Pinned report](https://github.com/velella-sh/offing/issues/1222)
