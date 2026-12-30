import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

import { Ajv2020 } from "ajv/dist/2020.js";

import { runCli } from "./cli-runner.js";
import { fixtureCommit, fixtureRoot, writeWorkflow } from "./upgrade-completeness-fixture.js";

test("opt-in ref diff reports 8/9 then 9/9 with exact location and preserves ordinary diff JSON and exits", async (t) => {
  const root = await fixtureRoot(t);
  const files = Array.from({ length: 8 }, (_, index) => `ci-${index}`);
  for (const name of [...files, "release"]) await writeWorkflow(root, name, "v4");
  await writeWorkflow(root, "historical", "v2");
  const base = fixtureCommit(root, "base");
  for (const name of files) await writeWorkflow(root, name, "v5");
  const partial = fixtureCommit(root, "partial");
  await writeWorkflow(root, "release", "v5");
  const complete = fixtureCommit(root, "complete");
  const range = `${base}..${partial}`;
  const plain = await runCli(["diff", range, root, "--json"]);
  const json = await runCli(["diff", range, root, "--upgrades", "--json"]);
  assert.equal(plain.code, json.code);
  const { upgradeReview, ...plainFields } = JSON.parse(json.stdout);
  assert.deepEqual(plainFields, JSON.parse(plain.stdout));
  const validate = new Ajv2020().compile(JSON.parse(await readFile("schemas/upgrade-review.v1.schema.json", "utf8")));
  assert.equal(validate(upgradeReview), true, JSON.stringify(validate.errors));
  const { updated, remaining, total, evidence } = upgradeReview.groups[0];
  assert.deepEqual([updated, remaining, total], [8, 1, 9]);
  assert.deepEqual(evidence.at(-1)?.head.location, { path: ".github/workflows/release.yml", line: 7 });
  const md = await runCli(["diff", range, root, "--upgrades"]);
  assert.match(md.stdout, /remaining: \.github\/workflows\/release.yml:7 \(v4\)/);
  const result = await runCli(["diff", `${base}..${complete}`, root, "--upgrades", "--json"]);
  const final = JSON.parse(result.stdout).upgradeReview.groups[0];
  assert.deepEqual([final.updated, final.remaining, final.total], [9, 0, 9]);
  assert.ok(final.evidence.every((item: { decision: { status: string } }) => item.decision.status === "updated"));
  assert.equal((await runCli(["diff", "--upgrades", "--replay", root])).code, 2);
  assert.equal((await runCli(["diff", "--merge-result", range, root])).code, 2);
});
