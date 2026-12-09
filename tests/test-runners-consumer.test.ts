import assert from "node:assert/strict";
import { cp, mkdtemp, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, test } from "node:test";

import { restoreFixtureNames } from "../src/fixture-names.js";
import { OffingError } from "../src/offing-error.js";
import { prepareContainerTestRun } from "../src/test-runners/consumer.js";
import { copyFixtureTree } from "./fixture-copies.js";

// Only preparation is exercised here: it freezes the plan without Docker. Running a plan needs a local
// Docker daemon, so the run tests stop at the tree check that happens before any container work.

const roots: string[] = [];
after(async () => {
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});

const fixture = (tool: string) => copyFixtureTree(resolve("tests/fixtures/test-runners", tool), roots);

async function refusal(promise: Promise<unknown>, message: RegExp): Promise<void> {
  await assert.rejects(promise, (error: unknown) => {
    assert.ok(error instanceof OffingError);
    assert.equal(error.code, "invalid-argument");
    assert.match(error.message, message);
    return true;
  });
}

for (const tool of ["npm", "pnpm", "yarn", "pytest", "tox", "go", "maven", "gradle"]) {
  test(`prepares a container test run for the ${tool} profile with the default autopilot config`, async () => {
    const root = await fixture(tool);
    const plan = await prepareContainerTestRun(root);
    assert.equal(plan.config.driver, "replay");
    assert.deepEqual(plan.config.tests, []);
    assert.equal(typeof plan.run, "function");
  });
}

test("a pnpm checkout with a bundled corepack archive still prepares", async () => {
  const root = await fixture("pnpm");
  await writeFile(join(root, ".offing-corepack.tgz"), "archive");
  const plan = await prepareContainerTestRun(root);
  assert.deepEqual(plan.config.tests, []);
});

test("configured autopilot tests replace the detected commands", async () => {
  const root = await fixture("npm");
  const tests = [
    ["npm", "test", "--", "--grep", "unit"],
    ["node", "--test"],
  ];
  await writeFile(join(root, ".offing.json"), JSON.stringify({ autopilot: { tests } }));
  const plan = await prepareContainerTestRun(root);
  assert.deepEqual(plan.config.tests, tests);
});

test("more than 64 configured test commands are refused", async () => {
  const root = await fixture("npm");
  const tests = Array.from({ length: 65 }, (_, index) => ["npm", "test", `--shard=${index}`]);
  await writeFile(join(root, ".offing.json"), JSON.stringify({ autopilot: { tests } }));
  await refusal(prepareContainerTestRun(root), /Limit an individual test run to 64 commands/);
});

test("an invalid committed configuration is refused before planning", async () => {
  const root = await fixture("npm");
  await writeFile(join(root, ".offing.json"), JSON.stringify({ autopilot: { driver: 7 } }));
  await refusal(prepareContainerTestRun(root), /Fix the committed Offing configuration/);
});

test("a checkout without exactly one supported test profile is refused", async () => {
  const empty = await mkdtemp(join(tmpdir(), "offing-consumer-empty-"));
  roots.push(empty);
  await refusal(prepareContainerTestRun(empty), /one supported pinned test profile/);

  await refusal(prepareContainerTestRun(await fixture("dotnet")), /one supported pinned test profile/);

  const mixed = await fixture("npm");
  await cp(resolve("tests/fixtures/test-runners/go"), mixed, { recursive: true });
  await restoreFixtureNames(mixed);
  await refusal(prepareContainerTestRun(mixed), /one supported pinned test profile/);
});

test("a checkout with a symbolic link is refused at preparation and again before a run", async () => {
  const linked = await fixture("npm");
  await symlink(join(linked, "package.json"), join(linked, "linked.json"));
  await refusal(prepareContainerTestRun(linked), /only regular files and directories/);

  const root = await fixture("npm");
  const plan = await prepareContainerTestRun(root);
  await symlink(join(root, "package.json"), join(root, "linked.json"));
  await refusal(plan.run(Number.MAX_SAFE_INTEGER), /only regular files and directories/);
});
