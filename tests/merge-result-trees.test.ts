import assert from "node:assert/strict";
import { rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

import { destinationOnly, verifyResultTree } from "../src/merge-result-review/trees.js";
import { inspectUpgradeRefs } from "../src/upgrade-completeness/render.js";
import { runCli } from "./cli-runner.js";
import { fixtureCommit, fixtureGit, fixtureRoot, writeWorkflow } from "./upgrade-completeness-fixture.js";

test("validates a provider merge and captures destination-only rename, additions and removals from immutable trees", async (t) => {
  const root = await fixtureRoot(t);
  await writeWorkflow(root, "ci", "v4");
  await writeWorkflow(root, "old", "v4");
  await writeWorkflow(root, "removed", "v4");
  const base = fixtureCommit(root, "base");
  fixtureGit(root, "switch", "-qc", "feature");
  await writeWorkflow(root, "ci", "v5");
  const head = fixtureCommit(root, "upgrade");
  fixtureGit(root, "switch", "-q", "destination");
  await writeWorkflow(root, "release", "v4");
  await rename(join(root, ".github/workflows/old.yml"), join(root, ".github/workflows/renamed.yml"));
  await rm(join(root, ".github/workflows/removed.yml"));
  const destination = fixtureCommit(root, "destination diverged");
  fixtureGit(root, "merge", "--no-ff", "-qm", "result", head);
  const result = fixtureGit(root, "rev-parse", "HEAD");
  const refs = { kind: "pull-request" as const, source: { base, head }, destination, result, fork: false };
  assert.equal(verifyResultTree(root, refs).status, "verified");
  assert.deepEqual(verifyResultTree(root, { ...refs, result: "1".repeat(40) }), {
    status: "unknown",
    reason: "result-object-unavailable",
  });
  assert.deepEqual(verifyResultTree(root, { ...refs, result: destination }), {
    status: "unknown",
    reason: "unverified-result-relationship",
  });
  const output = await inspectUpgradeRefs({ root, base, head, merge: refs });
  assert.equal(output.merge?.status, "reviewed");
  if (output.merge?.status !== "reviewed") return;
  assert.deepEqual(
    output.merge.destinationOnly.map(({ location }) => location.path),
    [".github/workflows/release.yml", ".github/workflows/renamed.yml"],
  );
  assert.deepEqual(
    destinationOnly([], output.merge.destinationOnly, [
      ...output.merge.destinationOnly,
      ...output.merge.destinationOnly,
    ]),
    output.merge.destinationOnly,
  );
  assert.equal(fixtureGit(root, "status", "--porcelain"), "");

  const payload = join(root, "event.json");
  const pr = { pull_request: { base: { sha: destination }, head: { sha: head } } };
  await writeFile(payload, JSON.stringify(pr));
  const options = { env: { GITHUB_EVENT_NAME: "pull_request", GITHUB_EVENT_PATH: payload, GITHUB_SHA: result } };
  const args = ["diff", `${base}..${head}`, root, "--upgrades", "--merge-result"];
  const cli = await runCli([...args, "--json"], options);
  assert.deepEqual(JSON.parse(cli.stdout).upgradeReview.merge, output.merge);
  const markdown = await runCli(args, options);
  assert.match(markdown.stdout, /Destination-only: \.github\/workflows\/release.yml:7/);
  const mismatched = await runCli(["diff", `${base}..${destination}`, root, "--upgrades", "--merge-result"], options);
  assert.match(mismatched.stdout, /Merge result unknown: invalid-ref/);

  await writeFile(payload, JSON.stringify({ merge_group: { base_sha: destination, head_sha: result } }));
  const queue = await runCli(["diff", `${destination}..${result}`, root, "--upgrades", "--merge-result", "--json"], {
    env: { ...options.env, GITHUB_EVENT_NAME: "merge_group" },
  });
  assert.equal(JSON.parse(queue.stdout).upgradeReview.merge.attribution, "group");
  await writeFile(payload, "{");
  assert.match((await runCli(args, options)).stdout, /Merge result unknown: invalid-ref/);
  assert.match(
    (await runCli(args, { env: { GITHUB_EVENT_NAME: "push" } })).stdout,
    /Merge result unknown: unsupported-event/,
  );
});
