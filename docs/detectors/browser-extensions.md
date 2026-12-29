# Browser extensions detector

Detector id: `browser-extensions` · Parser: `src/detectors/browser-extensions/parse.ts` · Rules: `pkg:generic/browser-extension/` in `registry/infrastructure.json` in [Ebb](https://github.com/velella-sh/ebb) · Fixtures: `tests/fixtures/browser-extensions/`

## What it reads

Every `manifest.json` that is a JSON object with a literal `manifest_version` of 2 or 3. Comments are allowed. It reports:

- Manifest V2, on the `manifest_version` line, once for each browser with a published end date (Chrome, consumer Edge). Each finding links the [Manifest V3 migration guide](https://developer.chrome.com/docs/extensions/develop/migrate).
- `browser_action` and `page_action` in a Manifest V3 extension.
- `browser_style: true` in a Manifest V3 extension, under `action`, `sidebar_action` or `options_ui`.

A key has one finding: Firefox's rule when the manifest declares `gecko` settings and Firefox has a rule for the key, Chrome's otherwise.

## Rules

Each finding links the browser vendor's source recorded on its Ebb rule; see [Lifecycle rules](../RULES.md).

## Limits

- Permissions are not reported: Ebb has no rule for a deprecated permission.
- Extension APIs used in scripts, such as `chrome.browserAction`, are not read from `manifest.json`.
- A web app manifest, a manifest that is not valid JSON, and manifests under `fixtures/`, `testdata/` or `vendor/` produce nothing.
- A manifest with `gecko` settings is still reported for Manifest V2, because the same package usually ships to Chromium browsers. Firefox itself still runs Manifest V2.
