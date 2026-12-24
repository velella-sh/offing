import assert from "node:assert/strict";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { parse } from "yaml";

import { orgDashboard } from "../src/org-dashboard/model.js";
import { runCli } from "./cli-runner.js";

const severities = { info: 0, low: 0, medium: 0, high: 1, critical: 0 };
const recording = {
  schemaVersion: "offing.fleet.v1",
  forecastAsOf: "2026-01-01",
  dataVersion: "1.2.3",
  repositories: 2,
  findings: 1,
  severities,
  byProduct: [],
  byOwner: [],
  byRepository: [
    { name: "org/app", findings: 1, severities, deadlines: ["2026-02-01"], nearestDeadline: "2026-02-01" },
  ],
  deadlines: [{ deadline: "2026-02-01", findings: 1, repositories: ["org/app"] }],
  repositoryStatus: [
    {
      name: "org/app",
      host: "https://github.com",
      defaultBranch: "main",
      commit: "a".repeat(40),
      status: "scanned",
      reason: null,
      forecastEvidence: {
        findings: [{ ruleId: "nodejs.runtime.20", location: { path: ".nvmrc" }, deadline: "2026-02-01", owners: [] }],
        noData: [],
      },
    },
    { name: "org/gone", host: "https://github.com", defaultBranch: null, commit: null, status: "failed", reason: "x" },
  ],
};

test("dashboard numbers are those of the recording, and an unread repository is not clean", () => {
  const { data, forecast } = orgDashboard(recording);
  assert.equal(data.dataVersion, "1.2.3");
  assert.deepEqual(data.summary, {
    repositories: 2,
    scanned: 1,
    unavailable: 1,
    findings: 1,
    withoutDeadlines: 0,
    new: null,
    closer: null,
    fixed: null,
  });
  assert.deepEqual(
    data.repositories.map(({ findings, due3 }) => [findings, due3]),
    [
      [1, 1],
      [null, null],
    ],
  );
  assert.deepEqual(data.deadlines, [{ id: "2026-02-01", deadline: "2026-02-01", findings: 1, repositories: 1 }]);
  assert.equal(data.forecast[0]?.findings, 1);
  assert.equal(orgDashboard(recording, forecast).data.summary.fixed, 0);
  assert.throws(() => orgDashboard({ ...recording, dataVersion: undefined }), /data version/u);
  assert.throws(() => orgDashboard(recording, { ...forecast, today: "2027-01-01" }), /newer/u);
});

test("the CLI writes the site source once and reports progress against the previous forecast", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-org-dashboard-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const fleet = join(root, "fleet.json");
  await writeFile(fleet, JSON.stringify(recording));
  const first = join(root, "first");
  const result = await runCli(["org-dashboard", fleet, "--out", first]);
  assert.equal(result.code, 0, result.stderr);
  assert.equal((await runCli(["org-dashboard", fleet, "--out", first])).code, 2);
  const page = await readFile(join(first, "index.md"), "utf8");
  const labels = [...page.matchAll(/"label":"([^"]*months)"/gu)].map((match) => match[1]);
  assert.deepEqual(labels, ["Within 3 months", "3 to 6 months", "6 to 12 months"]);
  const previous = join(first, "forecast.json");
  const second = join(root, "second");
  assert.equal((await runCli(["org-dashboard", fleet, "--out", second, "--previous", previous])).code, 0);
  assert.match(await readFile(join(second, "index.md"), "utf8"), /\*\*0\*\* fixed/u);
  assert.equal((await runCli(["org-dashboard", fleet])).code, 2);
});

test("the workflow template gives Pages write access to the deploy job only", async () => {
  const workflow = parse(await readFile("templates/workflows/offing-org-dashboard.yml", "utf8")) as {
    permissions: unknown;
    jobs: Record<"build" | "deploy", { permissions: unknown }>;
  };
  assert.deepEqual(workflow.permissions, {});
  assert.deepEqual(workflow.jobs.build.permissions, { contents: "read" });
  assert.deepEqual(workflow.jobs.deploy.permissions, { pages: "write", "id-token": "write" });
});
