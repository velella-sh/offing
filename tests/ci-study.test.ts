import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { scanWithBuiltIns } from "../src/scan-builtins.js";
import { capture, render, readStudy, reportFile, summarize, type Study } from "../tools/ci-study/study.js";
import { readCohort } from "../tools/state-of-eol/cohort.js";
import { defaultCohort } from "../tools/state-of-eol/scan.js";

test("a scanned checkout keeps each job's date and cause, and unknown jobs stay unknown", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-ci-study-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  await mkdir(join(root, ".github/workflows"), { recursive: true });
  await writeFile(
    join(root, ".github/workflows/ci.yml"),
    "on: push\njobs:\n  old:\n    runs-on: ubuntu-20.04\n    steps:\n      - run: make\n  fine:\n    runs-on: ubuntu-latest\n    steps:\n      - run: make\n",
  );
  const found = await capture(await scanWithBuiltIns(root, { noCache: true, scannedAt: "2026-12-28T00:00:00.000Z" }));
  assert.equal(found.workflows, 1);
  const [old, fine] = found.jobs;
  assert.match(old?.rule ?? "", /^github-actions\.runner\./);
  assert.ok(old?.date && old.source);
  assert.equal(fine?.date, undefined);
});

test("shares count repositories once and split broken from about to break", () => {
  const job = (date?: string, unjudged?: string) => ({
    path: "w",
    job: "j",
    line: 1,
    ...(date ? { date, rule: `r-${date}`, source: "https://example.com" } : {}),
    ...(unjudged ? { unjudged } : {}),
  });
  const row = (repository: string, jobs: ReturnType<typeof job>[]) => ({
    repository,
    commit: "0".repeat(40),
    status: "scanned" as const,
    workflows: jobs.length > 0 ? 1 : 0,
    jobs,
  });
  const study: Study = {
    schemaVersion: "offing.ci-study.v1",
    asOf: "2026-12-28",
    cohortDigest: "",
    sourceCommit: "",
    offing: "0",
    data: { version: "0", digest: null },
    rows: [
      row("a/broken", [job("2025-01-01"), job("2027-01-01")]),
      row("a/soon", [job("2027-06-26"), job("2027-06-27")]),
      row("a/unknown", [job(undefined, "dynamic"), job()]),
      row("a/none", []),
      { repository: "a/failed", commit: "0".repeat(40), status: "failed", reason: "gone" },
    ],
  };
  const total = summarize(study);
  assert.deepEqual(total.jobs, { broken: 1, soon: 2, later: 1, unjudged: 1, undated: 1 });
  assert.deepEqual(total.repositories, { broken: 1, soonOnly: 1, unclassified: 0 });
  assert.deepEqual([total.cohort, total.scanned, total.withJobs], [5, 4, 3]);
});

test("the published report is exactly what the raw results say, over the whole cohort", async () => {
  const [study, cohort] = await Promise.all([readStudy(), readCohort(defaultCohort)]);
  assert.deepEqual(
    study.rows.map(({ repository, commit }) => [repository, commit]),
    cohort.repositories.map(({ repository, commit }) => [repository, commit]),
  );
  assert.equal(await readFile(reportFile, "utf8"), render(study));
});
