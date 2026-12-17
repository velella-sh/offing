import assert from "node:assert/strict";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { PUBLIC_VALIDATION_SCHEMA_VERSION } from "../benchmarks/corpus-result.js";
import { buildIndex, writeIndex } from "../tools/eol-index.js";

const pin = {
  scannedAt: "2026-12-14T05:17:00.000Z",
  offingCommit: "a".repeat(40),
  ebbVersion: "0.2.1",
  stale: false,
  runId: "13750",
  attempt: "1",
};
const row = {
  repository: "Owner/Repo",
  commit: "b".repeat(40),
  findings: [{ ruleId: "sample", path: "package.json", severity: "high" }],
};
const report = {
  schemaVersion: PUBLIC_VALIDATION_SCHEMA_VERSION,
  fullRun: true,
  mode: "verify",
  summary: { repositoryCount: 1, findingCount: 1, falsePositives: 0, falseNegatives: 0, scanErrors: 0 },
  thresholdViolations: [],
  recallViolations: [],
  repositories: [row],
};

test("public index replays the corpus counts and writes a versioned repository page and matching Offing badge", async () => {
  const dir = await mkdtemp(join(tmpdir(), "offing-eol-index-"));
  try {
    const bytes = JSON.stringify(report);
    const { index } = buildIndex(bytes, pin);
    await writeIndex(dir, bytes, pin);
    const read = (path: string) => readFile(join(dir, path), "utf8");
    assert.deepEqual(JSON.parse(await read("eol-index/snapshot.json")), index);
    assert.equal(index.findingCount, 1);
    assert.match(index.reportSha256, /^[a-f0-9]{64}$/);
    assert.match(
      await read("_data/eol-index.html"),
      /<a href="\/offing\/eol-index\/repositories\/owner\/repo\/">Owner\/Repo<\/a><\/th><td>1<\/td>/,
    );
    const page = await read("eol-index/repositories/owner/repo/index.md");
    assert.match(page, /2026-12-14/);
    assert.match(page, /ebb\/releases\/tag\/v0\.2\.1/);
    assert.ok(page.includes(`/commit/${row.commit}`));
    assert.match(await read("eol-index/repositories/owner/repo/badge.svg"), /<title>offing: 1 high<\/title>/);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});

test("index rejects partial, failed, inconsistent and unsafe corpus records", () => {
  const build = (value: typeof report) => buildIndex(JSON.stringify(value), pin);
  assert.throws(() => build({ ...report, fullRun: false }), /complete, successful/);
  assert.throws(() => build({ ...report, summary: { ...report.summary, scanErrors: 1 } }), /complete, successful/);
  assert.equal(build({ ...report, summary: { ...report.summary, falsePositives: 1 } }).index.findingCount, 1);
  assert.throws(() => build({ ...report, summary: { ...report.summary, findingCount: 9 } }), /counts do not match/);
  assert.throws(() => build({ ...report, repositories: [{ ...row, repository: "owner/.." }] }), /Invalid or duplicate/);
  assert.throws(() => build({ ...report, repositories: [row, row] }), /Invalid or duplicate/);
  assert.throws(
    () =>
      build({
        ...report,
        repositories: [
          { ...row, findings: [{ ...row.findings[0], ruleId: "sample", path: "package.json", severity: "invalid" }] },
        ],
      }),
    /Missing severity/,
  );
});
