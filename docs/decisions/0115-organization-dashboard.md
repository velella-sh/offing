# 0115. Organization dashboard from one Fleet recording

Status: Accepted

`offing org-dashboard <fleet.json> --out <dir>` turns one Fleet recording with forecast evidence into a
[Mizzen](https://github.com/velella-sh/mizzen) site source and two JSON files: `dashboard.json`
(`offing.org-dashboard.v1`) and `forecast.json` (the existing `offing.fleet-forecast.v1`). It scans nothing
and uses no network.

Finding and deadline counts are copied from the recording and the forecast reuses the fleet forecast, so a
published number can be checked against the JSON of its run. A repository that was not read has `null`
counts.

The data must name the Ebb data version that produced it, so `offing.fleet.v1` gains an optional
`dataVersion`, written only with `--forecast-input`. Older recordings stay valid for every other command;
`org-dashboard` asks for a new one.

Progress is the difference from a previous fleet forecast, passed with `--previous`. Offing keeps no
history of its own.
