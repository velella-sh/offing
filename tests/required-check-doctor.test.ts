import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { runCli } from "./cli-runner.js";
import { fixtureRoot } from "./upgrade-completeness-fixture.js";

test("doctor attributes workflow risks and optional branch rules without changing status", async (t) => {
  const root = await fixtureRoot(t);
  await writeFile(
    join(root, ".github/workflows/check.yml"),
    "on:\n  pull_request:\n    paths-ignore: ['docs/**']\njobs:\n  verify:\n    runs-on: ubuntu-latest\n",
  );
  const rules = join(root, "rules.json");
  const facts = { branch: "release", source: "ruleset 7", checks: ["verify", "old-name"], queue: true };
  await writeFile(rules, JSON.stringify(facts));
  const args = ["doctor", root, "--ci", "--ci-branch", "release", "--ci-rules", rules];
  const known = await runCli(args);
  assert.equal(known.code, 0, known.stderr);
  assert.match(known.stdout, /Ruleset facts: ruleset 7/);
  assert.match(known.stdout, /missing-merge-group: verify \(\.github\/workflows\/check.yml:\d+\)/);
  assert.match(known.stdout, /trigger-filter: verify/);
  assert.match(known.stdout, /missing-check: old-name/);
  await writeFile(rules, JSON.stringify({ ...facts, queue: false }));
  assert.doesNotMatch((await runCli(args)).stdout, /missing-merge-group/);
  assert.match((await runCli(["doctor", root, "--ci"])).stdout, /derived from workflow files/);
});

test("doctor CI reports incompatible options and unusable rules files", async (t) => {
  const root = await fixtureRoot(t);
  const rules = join(root, "rules.json");
  const args = ["doctor", root, "--ci"];
  for (const flags of [["--json"], ["--ci-rules"], ["--ci-branch"]]) {
    const invalid = await runCli([...args, ...flags]);
    assert.equal(invalid.code, 2);
    assert.match(invalid.stderr, /Usage: offing doctor/);
  }
  const missing = await runCli([...args, "--ci-rules", rules]);
  assert.equal(missing.code, 2);
  assert.match(missing.stderr, /needs a readable JSON file/);
  await writeFile(rules, "{");
  const malformed = await runCli([...args, "--ci-rules", rules]);
  assert.equal(malformed.code, 2);
  assert.match(malformed.stderr, /JSON/);
});
