---
title: Offing demo recordings
---

# Offing demo recordings

## Guard a package install

The guard flags `request@2.88.2` before npm installs it. The example uses npm's dry-run and offline options.

:::cli-demo
$ offing guard --data-version bundled npm install --dry-run --offline request@2.88.2
request is deprecated
:::

[Watch the guard](guard.mp4) · [Read the captions](guard.srt) · [Download the GIF](guard.gif)

The recorded Codex run shows the refusal and the fallback to native fetch. [Watch the Codex replay](guard-agent.mp4) · [Read the captions](guard-agent.srt)

## Review a pull request

Offing's hosted review flagged the added dependency in `package.json` and linked the npm evidence. The GIF replays an excerpt of that review. It shows the original location, finding, replacement and source.

[Watch the review replay](agent-review.gif) · [Read the captions](agent-review.srt) · [See the hosted example](https://velella.sh/offing/AGENT_REVIEW/#hosted-example)

## Forecast lifecycle deadlines

The forecast groups known deadlines into three time horizons. [Watch the forecast](forecast.mp4) · [Read the captions](forecast.srt) · [Download the GIF](forecast.gif)

## Fleet, drift and lineage

These are recorded from the published CLI against repository fixtures.

- [Fleet forecast](fleet.gif): a saved capture of the 20-repository campaign fixture, grouped by owner as of 2025-03-01. All 20 repositories reach the Node.js 18 deadline within three months.
- [Runtime drift](drift.gif): every Node.js and Python pin of the drifted fixture, with Node.js pins selecting releases 18 and 22.
- [Image lineage](lineage.gif): each container base image of the gallery example with its end-of-life date.

## Candidate recordings

These come from a candidate packed with `npm pack`, not from a published release. Rebuild them all with `bash demos/build.sh --candidate`. After the release, record each with `--record <name>`.

- [Actions rescue](actions-rescue.gif): previews the workflow fixes on a sample workflow.
- [Weekly bot](eol-bot.gif): a recorded autopilot replay with tests in pinned Docker. No model is running.
- [Organization dashboard](org-dashboard.gif): exports data from a sample two-repository Fleet recording.
- [Upgrade on demand](upgrade-on-demand.gif): previews moving Node.js pins to 24.
- Agent hook replays for [Claude Code](agents-fresh-claude-code.gif), [Codex](agents-fresh-codex.gif) and [Cursor](agents-fresh-cursor.gif): a recorded hook payload is replayed. No agent host or model is running.

## First-run candidate

The [first-run recording](first-run.gif) shows the Node.js gallery fixture. Its final line reads:

> Autopilot can fix 1; run offing autopilot . --dry-run --wave 0 to preview.

The [tape](https://github.com/velella-sh/offing/blob/main/demos/first-run.tape) waits for the same line as the first-run snapshot. This recording uses the candidate packed from commit `1e6d1225` with bundled data. The tarball reports `0.1.1` and has SHA-256 `0639a32042c9d2c9071b84b5b1630c20313d04aed594055f60f1584ceb811de3`. The published 0.1.1 package shows help for this invocation.

## Release recording manifest

The [manifest](manifest.json) records the npm version and the tape, caption, and media digests for the release-built forecast, guard, Codex guard, pinned review, Fleet, drift, lineage and README hero recordings. Every file in `docs/demos/` and `docs/assets/demos/` is checked against the inventory, apart from this guide, the manifest, and the empty directory marker. All GIFs must be smaller than 3 MB.

The inventory also records supplemental media by exact file and source commit. The seven historical README recordings of baseline, check, explain, fix, lookup, scan, and setup preserve the bytes from [the original recording change](https://github.com/velella-sh/offing/commit/08709fe36c752c64a3310599a1ea913dbc4a158b). The Autopilot GIF shows the [source replay](https://github.com/velella-sh/offing/commit/b821f1ce170475aea318e7e72dc93a1c1af700ee), and the first-run GIF uses the candidate described above. These files carry their own provenance in the manifest. Regenerating the manifest rejects a supplemental file whose bytes differ from its recorded source. Regenerate a released export against the published CLI before claiming its package version.

After building the featured exports from the selected npm version, run:

```bash
node dist/tools/demo-manifest.js --check-captions
node dist/tools/demo-manifest.js --write 0.1.3
node dist/tools/demo-manifest.js --check 0.1.3
```

The Demos check validates the committed manifest and smoke-renders the tapes. The pinned guard-agent replay additionally compares the resulting video with the committed bytes. The pull request workflow also encodes a different caption from the same frames in a temporary directory. It checks that the old manifest rejects that MP4 and that a refreshed manifest accepts it.

## Rebuild

From a fresh checkout, install Node.js 22+, VHS 0.12.1, ttyd, FFmpeg with
`libass` and `libx264`, a Chromium-based browser, JetBrains Mono, and Docker.
Build the gallery with these commands.

```bash
npm ci
OFFING_VERSION=0.1.1 bash demos/build.sh
```

The script installs that exact npm version once with package scripts disabled.
The build turns the timed caption cues in the tapes into SRT files. The hosted review is a GIF replay of pinned evidence with a separate caption file. The guard and forecast tapes export 12 fps GIFs with 128-color palettes and captioned MP4s. The checkout supplies the example files. The
[Codex replay](https://github.com/velella-sh/offing/blob/main/demos/SCRIPT.md)
uses a digest-pinned Docker renderer and preserves the recorded prompt, refusal,
and fallback. The published 0.1.1 CLI predates the Codex write hook, so the
released-package replay validates the finding with `offing check` and uses
the original recording for the refusal text. Rebuild just that MP4 with
`OFFING_VERSION=0.1.1 bash demos/build.sh --record guard-agent`.

Run `OFFING_VERSION=0.1.1 bash demos/build.sh --check guard-agent` to check
the replay against that release. Use `bash demos/build.sh --check-source`
to smoke-test all tapes against the checkout, as pull request CI does. The Codex
replay check compares two 30-second rebuilds and the checked-in MP4. The other
tape checks shorten display pauses. The checks discard the rendered files.
The Demos workflow compares the inventory version with the latest published GitHub release. Dispatch it with an exact version to install that package and replay the released recordings. Pass a tape name to the local check when you want to replay one tape. Test the first-run tape from a candidate with
`bash demos/build.sh --check-source first-run`.

After a stable release, the Release demos workflow rebuilds the recordings listed under `recordings` in the manifest, verifies their digests, and opens a review PR when files change. Approve the automated PR's checks in GitHub before merging. Dispatch Release demos with a published stable tag to preview recording changes as a downloadable patch.

## Other tape sources

The tape sources live under `demos/`. From the repository root, run
`OFFING_VERSION=0.1.1 bash demos/build.sh --record <name>` to record one tape.

| Tape | Source |
| --- | --- |
| [countdown.tape](https://github.com/velella-sh/offing/blob/main/demos/countdown.tape) | `gallery` example and `offing countdown` |
| [fix-show.tape](https://github.com/velella-sh/offing/blob/main/demos/fix-show.tape) | `codemods/dockerfile-legacy` example and `offing fix --show` |
| [glance.tape](https://github.com/velella-sh/offing/blob/main/demos/glance.tape) | `gallery` example and `offing glance` |
| [prompt.tape](https://github.com/velella-sh/offing/blob/main/demos/prompt.tape) | `demo` example and `offing prompt` |
| [timelapse.tape](https://github.com/velella-sh/offing/blob/main/demos/timelapse.tape) | Current checkout and `offing timelapse` |
| [watch-board.tape](https://github.com/velella-sh/offing/blob/main/demos/watch-board.tape) | Isolated watch list and `offing watch --board` |
| [wrapped.tape](https://github.com/velella-sh/offing/blob/main/demos/wrapped.tape) | Two dated example commits and `offing wrapped` |
