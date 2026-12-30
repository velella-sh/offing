import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { Ajv2020 } from "ajv/dist/2020.js";

import { companionActionSummary } from "../src/dependency-bot-companion/adapter.js";
import { runCli } from "./cli-runner.js";
import { fixtureCommit, fixtureGit, fixtureRoot } from "./upgrade-completeness-fixture.js";

test("public JSON and PR summary identify advisory and removed validation with unavailable fork evidence", async (t) => {
  const input = "tests/fixtures/migration-evidence-review";
  const expected = JSON.parse(await readFile(join(input, "expected.json"), "utf8"));
  const root = await fixtureRoot(t);
  const workflow = join(root, ".github/workflows/ci.yml");
  await writeFile(workflow, await readFile(join(input, "before.yml")));
  const base = fixtureCommit(root, "base");
  fixtureGit(root, "switch", "-qc", "feature");
  await writeFile(workflow, await readFile(join(input, "after.yml")));
  const head = fixtureCommit(root, "head");
  fixtureGit(root, "switch", "-q", "destination");
  fixtureGit(root, "merge", "--no-ff", "-qm", "result", head);
  const result = fixtureGit(root, "rev-parse", "HEAD");
  const payload = {
    pull_request: {
      base: { sha: base, repo: { full_name: "origin/project" } },
      head: { sha: head, repo: { full_name: "fork/project" } },
    },
  };
  const path = join(root, "event.json");
  await writeFile(path, JSON.stringify(payload));
  const env = { GITHUB_EVENT_NAME: "pull_request", GITHUB_EVENT_PATH: path, GITHUB_SHA: result };
  const args = ["diff", base + ".." + head, root, "--upgrades", "--json"];
  const offline = JSON.parse((await runCli(args)).stdout).upgradeReview.verification;
  assert.equal(offline.migration[0].runs[0].evidence.reason, expected.offline);
  assert.equal(offline.head, head);
  const fork = JSON.parse((await runCli([...args, "--merge-result"], { env })).stdout).upgradeReview;
  const validate = new Ajv2020().compile(JSON.parse(await readFile("schemas/upgrade-review.v1.schema.json", "utf8")));
  assert.equal(validate(fork), true, JSON.stringify(validate.errors));
  assert.equal(fork.verification.head, result);
  const [evidence] = fork.verification.migration;
  assert.deepEqual(
    evidence.configuration.map(({ reason }: { reason: string }) => reason),
    expected.configuration,
  );
  assert.deepEqual(evidence.runs[0].evidence, { status: "unknown", reason: expected.fork });
  assert.deepEqual(evidence.proof, { status: "unknown", reason: "proof-unavailable" });
  const text = await runCli([...args.slice(0, -1), "--merge-result"], { env });
  assert.match(text.stdout, /Verification evidence/);
  assert.match(text.stdout, /actions\/setup-node: validation-advisory/);
  assert.match(text.stdout, /actions\/setup-node: validation-removed/);
  assert.match(text.stdout, /fork-evidence-unavailable/);
  const summary = await companionActionSummary(root, env, payload);
  for (const reason of [...expected.configuration, expected.fork]) assert.ok(summary.includes(reason), summary);
});
