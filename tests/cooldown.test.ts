import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test, { type TestContext } from "node:test";

import { planAutopilot } from "../src/autopilot/plan.js";
import { startRun } from "../src/autopilot/state.js";
import { validateConfig } from "../src/config.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import { planFixReport } from "../src/fix/index.js";
import { planRuntimeUpgrade, upgradeTarget } from "../src/fix/runtime-upgrade.js";
import { planUpgrade } from "../src/upgrade/direct.js";

// Python 3.14 was released on 2025-10-07, three days before this day.
const DAY = "2025-10-10";
const LATER = "2025-11-06";

async function repository(t: TestContext, files: Record<string, string>): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-cooldown-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  for (const [name, text] of Object.entries(files)) await writeFile(join(root, name), text);
  return root;
}

const config = (cooldown: number) => JSON.stringify({ cooldown });

test("a release newer than the cooldown is not selected, and is once it is old enough", async (t) => {
  assert.equal(await upgradeTarget("python", DAY, "3.14"), "3.14");
  assert.equal(await upgradeTarget("python", DAY, "3.14", 30), undefined);
  assert.equal(await upgradeTarget("python", LATER, "3.14", 30), "3.14");

  const root = await repository(t, { ".offing.json": config(30), ".python-version": "3.14\n" });
  const held = await planRuntimeUpgrade(root, "python", DAY);
  assert.equal(held.target, undefined);
  assert.deepEqual(held.patches, []);
  assert.match(held.note, /Python 3\.14 is not selected: it was released on 2025-10-07/);

  const allowed = await planRuntimeUpgrade(root, "python", LATER);
  assert.equal(allowed.target, "3.14");
  assert.match(allowed.note, /released on 2025-10-07, so it passes the 30-day cooldown/);
});

test("a Go line has no release date, so a cooldown selects none", async (t) => {
  const root = await repository(t, { ".offing.json": config(1), "go.mod": "module a\n\ngo 1.20\n" });
  const plan = await planRuntimeUpgrade(root, "go", DAY);
  assert.equal(plan.target, undefined);
  assert.match(plan.note, /Ebb records no release date for Go releases/);
});

test("upgrade holds back a new or undated version before any package manager runs", async (t) => {
  const root = await repository(t, {
    ".offing.json": config(30),
    ".python-version": "3.13\n",
    "package.json": '{ "dependencies": { "left-pad": "1.0.0" } }\n',
  });
  execFileSync("git", ["init", "-q"], { cwd: root }); // the image planner lists tracked files
  const never = () => Promise.reject(new Error("the package manager must not run"));

  const fresh = await planUpgrade(root, "python", "3.14", never, DAY);
  assert.deepEqual(fresh.changes, []);
  assert.match(fresh.refusals.join(), /released on 2025-10-07, less than 30 days/);

  // Ebb's release table dates left-pad 1.3.0 at 2018-04-09.
  const young = await planUpgrade(root, "left-pad", "1.3.0", never, "2018-04-20");
  assert.match(young.refusals.join(), /released on 2018-04-09, less than 30 days/);
  const dated = await planUpgrade(root, "left-pad", "1.3.0", never, DAY);
  assert.equal(dated.changes.length, 1);

  const undated = await planUpgrade(root, "left-pad", "99.0.0", never, DAY);
  assert.deepEqual(undated.changes, []);
  assert.match(undated.refusals.join(), /Ebb records no release date/);

  const old = await planUpgrade(root, "python", "3.14", never, LATER);
  assert.equal(old.changes.length, 1);
  assert.match(old.note ?? "", /passes the 30-day cooldown/);
});

test("fix refuses an undated target and states the cooldown", async (t) => {
  const root = await repository(t, { ".offing.json": config(7), Dockerfile: "FROM node:16\n" });
  const plan = await planFixReport(await scanRepository(root, builtInDetectors, { noCache: true }));
  assert.deepEqual(plan.patches, []);
  assert.match(plan.refusals.map(({ reason }) => reason).join(), /A newer image tag is not selected/);
  assert.match(plan.note ?? "", /at least 7 days before/);
});

test("Autopilot stops on a requested target the cooldown holds back", async (t) => {
  const root = await repository(t, { ".offing.json": config(30) });
  const target = { runtime: "go", version: "1.25" };
  await assert.rejects(planAutopilot(root, startRun("dry-run"), { target }), /go@1\.25 is not selected/);
});

test("cooldown accepts whole days only", () => {
  assert.equal(validateConfig({ cooldown: 7 }).cooldown, 7);
  for (const cooldown of [-1, 1.5, "7", 4000]) assert.throws(() => validateConfig({ cooldown }), /Invalid cooldown/);
});

test("each dated fixer refuses with the cooldown as its reason", async (t) => {
  // Ten years: longer than any line the fixers would move to has been out.
  const root = await repository(t, {
    ".offing.json": config(3650),
    ".nvmrc": "16\n",
    "pyproject.toml": '[project]\nname = "a"\nversion = "1.0.0"\nrequires-python = ">=3.8"\n',
    "package.json": '{ "dependencies": { "@humanwhocodes/object-schema": "2.0.3" } }\n',
  });
  const plan = await planFixReport(await scanRepository(root, builtInDetectors, { noCache: true }));
  const reasons = new Map(plan.refusals.map(({ fixer, reason }) => [fixer, reason]));
  assert.deepEqual(plan.patches, []);
  assert.match(reasons.get("runtime-pins") ?? "", /node \d+ is not selected: it was released on/);
  assert.match(reasons.get("python") ?? "", /Python 3\.\d+ is not selected: it was released on/);
  assert.match(reasons.get("codemods") ?? "", /Offing cannot check its release date/);
});
