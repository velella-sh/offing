import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { Ajv2020 } from "ajv/dist/2020.js";

import { companionActionSummary } from "../src/dependency-bot-companion/adapter.js";
import { runCli } from "./cli-runner.js";
import { fixtureCommit, fixtureRoot } from "./upgrade-completeness-fixture.js";

test("reports the lost PR coverage while keeping scheduled coverage and intentional scope changes separate", async (t) => {
  const root = await fixtureRoot(t);
  const dir = join(root, ".github/workflows");
  const fixture = "tests/fixtures/support-matrix-verification";
  const ci = await readFile(join(fixture, "ci.yml"), "utf8");
  await writeFile(join(dir, "ci.yml"), ci);
  await writeFile(join(dir, "scheduled.yml"), await readFile(join(fixture, "scheduled.yml")));
  await writeFile(join(root, "package.json"), '{"engines":{"node":">=20"},"scripts":{"test":"exit 90"}}\n');
  await mkdir(join(root, ".offing"));
  const policy = join(root, ".offing/support-matrix.yml");
  await writeFile(policy, 'version: 1\nworkspaces:\n  ".":\n    node: ["20", "22", "24"]\n');
  const base = fixtureCommit(root, "Node 20 22 24 in PR CI");
  await writeFile(join(dir, "ci.yml"), ci.replace("20, 22, 24", "22, 24"));
  const head = fixtureCommit(root, "Nightly only for Node 20");
  const run = async (target: string) => {
    const report = JSON.parse(
      (await runCli(["diff", base + ".." + target, root, "--upgrades", "--json"])).stdout,
    ).upgradeReview;
    const validate = new Ajv2020().compile(JSON.parse(await readFile("schemas/upgrade-review.v1.schema.json", "utf8")));
    assert.equal(validate(report), true, JSON.stringify(validate.errors));
    return report.verification.support;
  };
  const [row, extra] = await run(head);
  assert.equal(extra, undefined);
  assert.deepEqual(
    [row.version, row.trigger, row.reason, row.support],
    ["20", "pull_request", "coverage-regression", "committed"],
  );
  assert.deepEqual(row.reviewOptions, ["restore-tests", "revise-support-scope"]);
  assert.equal(row.lost[0].path, ".github/workflows/ci.yml");
  assert.deepEqual(
    row.retained.map(({ trigger, configuration, run }: (typeof row.retained)[number]) => [
      trigger,
      configuration,
      run.reason,
    ]),
    [["schedule", "configured", "configuration-only"]],
  );
  const text = await runCli(["diff", base + ".." + head, root, "--upgrades"]);
  assert.match(text.stdout, /node 20 \(\., pull_request\): coverage-regression/);
  assert.match(text.stdout, /schedule: configured/);
  assert.match(text.stdout, /restore tests or revise the declared support scope/);
  const summary = await companionActionSummary(
    root,
    { GITHUB_EVENT_NAME: "merge_group", GITHUB_SHA: head },
    { merge_group: { base_sha: base, head_sha: head } },
  );
  assert.match(summary, /Support coverage:.*coverage-regression.*schedule configured.*restore tests/);
  await writeFile(policy, 'version: 1\nworkspaces:\n  ".":\n    node: ["22", "24"]\n');
  const reduction = fixtureCommit(root, "Explicitly reduce supported scope");
  const [deliberate] = await run(reduction);
  assert.equal(deliberate.reason, "scope-reduced");
  assert.equal(deliberate.support, "allowed-by-manifest");
});
