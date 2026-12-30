import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { parse } from "yaml";
import { planInstallation } from "../src/ci-adoption/index.js";
import { managedMergeQueue, renderInstallation } from "../src/ci-adoption/workflow.js";
import { runCli } from "./cli-runner.js";
import { fixtureRoot } from "./upgrade-completeness-fixture.js";

test("fresh queue-enabled templates keep the Offing job present on docs-only, fork and merge-group events", async (t) => {
  const root = await fixtureRoot(t);
  const old = parse(renderInstallation("protect"));
  assert.deepEqual(old.on, ["pull_request"]);
  const result = await runCli(["init", root, "--ci", "protect", "--merge-queue", "--yes"]);
  assert.equal(result.code, 0, result.stderr);
  const file = join(root, ".github/workflows/offing.yml");
  const source = await readFile(file, "utf8");
  const queued = parse(source);
  assert.deepEqual(queued.on, ["pull_request", "merge_group"]);
  assert.deepEqual(queued.permissions, { contents: "read" });
  assert.equal(queued.jobs.lifecycle.name, old.jobs.lifecycle.name);
  assert.equal(queued.jobs.lifecycle.if, undefined);
  assert.deepEqual(queued.jobs.lifecycle.steps[1].with, {
    mode: "ci",
    "ci-mode": "protect",
    "fail-on-severity": "high",
  });
  assert.equal((await runCli(["init", root, "--ci", "observe", "--yes"])).code, 0);
  assert.ok(managedMergeQueue(await readFile(file, "utf8")));
  assert.equal(managedMergeQueue(renderInstallation("protect")), false);
});

test("queue opt-in refuses existing-job and shared-template configurations", async (t) => {
  const root = await fixtureRoot(t);
  const file = ".github/workflows/check.yml";
  await writeFile(
    join(root, file),
    "on: pull_request\njobs:\n  check:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo check\n",
  );
  const job = await runCli(["init", root, "--ci", "protect", "--job", `${file}#check`, "--merge-queue", "--dry-run"]);
  assert.match(job.stdout, /require a standalone Offing workflow/);
  assert.equal(job.code, 1);
  assert.deepEqual(
    await planInstallation(root, "protect", {
      mergeQueue: true,
      template: { repository: "owner/project", commit: "a".repeat(40), path: ".github/workflows/ci.yml" },
    }),
    { status: "review", reason: "Merge queue checks require a standalone workflow with one scan scope." },
  );
});
