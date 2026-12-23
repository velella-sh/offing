---
title: Organization dashboard
description: Publish end-of-life deadlines for every repository of an organization.
---

# Organization dashboard

A static dashboard of every repository in an organization: findings, deadlines,
the 3, 6 and 12 month forecast, and what changed since the previous run. It is
built from one Fleet recording with [Mizzen](https://github.com/velella-sh/mizzen)
and [Lateen](https://github.com/velella-sh/lateen).

The [Velella organization dashboard](https://velella.sh/offing/org-dashboard/) is
the live sample. It is rebuilt with each documentation deployment, and the
deployment checks the public numbers against the Fleet JSON of the same run.

## Build it locally

```sh
offing fleet <organization> --json --forecast-input > fleet.json
offing org-dashboard fleet.json --out dashboard
mizzen build dashboard --theme node_modules/@velella/lateen --out dashboard-site
```

`org-dashboard` writes Markdown, `mizzen.yml`, three collections under `_data/`,
`dashboard.json` ([schema](https://github.com/velella-sh/offing/blob/main/schemas/org-dashboard.v1.schema.json))
and `forecast.json`. `dashboard.json` names the recording day and the Ebb data
version. Its finding and deadline counts are those of `fleet.json`, and
`forecast.json` is what `offing forecast --fleet fleet.json --json` reports.

Pass the earlier `forecast.json` with `--previous` to count fixed, new and closer
deadlines. A repository that could not be read is listed with empty counts.

## Publish it with GitHub Pages

1. Copy `templates/workflows/offing-org-dashboard.yml` from the installed Offing
   package to `.github/workflows/` in a repository of the organization.
2. Commit a package lock that pins an Offing build supplying `org-dashboard`,
   with `@velella/mizzen` and `@velella/lateen`.
3. Set the repository's Pages source to GitHub Actions.

The workflow runs weekly and on demand. It reads the previous `forecast.json`
from `https://<owner>.github.io/<repository>/`; set the
`OFFING_DASHBOARD_URL` variable when the site has a custom domain. Only the
deploy job can write Pages.

The default token lists public repositories and the repository that runs the
workflow. To include private repositories, add an `OFFING_DASHBOARD_TOKEN`
secret with Metadata and Contents read access. The published site then shows
their names, and `forecast.json` shows file paths, rule IDs and owners, so
restrict the site's visibility first.
