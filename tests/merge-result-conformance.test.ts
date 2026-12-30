import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { runCli } from "./cli-runner.js";
import { fixtureCommit, fixtureGit, fixtureRoot, writeWorkflow } from "./upgrade-completeness-fixture.js";

test("the public merge review distinguishes source, moving destination, queue attribution and unavailable results", async (t) => {
  const expected = JSON.parse(await readFile("tests/fixtures/merge-result-review/expected.json", "utf8"));
  const root = await fixtureRoot(t);
  const names = Array.from({ length: 8 }, (_, index) => `ci-${index}`);
  for (const name of names) await writeWorkflow(root, name, "v4");
  const base = fixtureCommit(root, "original base");
  fixtureGit(root, "switch", "-qc", "feature");
  for (const name of names) await writeWorkflow(root, name, "v5");
  const head = fixtureCommit(root, "upgrade all eight");
  fixtureGit(root, "switch", "-q", "destination");
  await writeWorkflow(root, "ninth", "v4");
  const destination = fixtureCommit(root, "add occurrence");
  fixtureGit(root, "merge", "--no-ff", "-qm", "result", head);
  const sha = fixtureGit(root, "rev-parse", "HEAD");
  const path = join(root, "event.json");
  await writeFile(path, JSON.stringify({ pull_request: { base: { sha: destination }, head: { sha: head } } }));
  const args = ["diff", `${base}..${head}`, root, "--upgrades", "--merge-result", "--json"];
  const run = async (result: string | undefined) =>
    JSON.parse(
      (
        await runCli(args, {
          env: { GITHUB_EVENT_NAME: "pull_request", GITHUB_EVENT_PATH: path, GITHUB_SHA: result },
        })
      ).stdout,
    ).upgradeReview.merge;
  const merge = await run(sha);
  assert.equal(merge.attribution, "pull-request");
  assert.deepEqual(merge.refs, { kind: "pull-request", source: { base, head }, destination, result: sha, fork: false });
  assert.deepEqual({ updated: merge.original[0].updated, total: merge.original[0].total }, expected.original);
  const { updated, total, remaining } = merge.groups[0];
  assert.deepEqual({ updated, total, remaining }, expected.result);
  assert.deepEqual(
    merge.destinationOnly.map(({ location }: { location: { path: string } }) => location.path),
    [expected.destinationOnly],
  );
  assert.equal((await run("f".repeat(40))).reason, expected.unavailable);
  assert.equal((await run(undefined)).reason, expected.conflict);
  await writeFile(path, JSON.stringify({ merge_group: { base_sha: destination, head_sha: sha } }));
  const queued = await runCli(["diff", `${destination}..${sha}`, root, "--upgrades", "--merge-result", "--json"], {
    env: { GITHUB_EVENT_NAME: "merge_group", GITHUB_EVENT_PATH: path, GITHUB_SHA: sha },
  });
  const group = JSON.parse(queued.stdout).upgradeReview.merge;
  assert.equal(group.attribution, "group");
  assert.equal(group.groups[0].remaining, expected.result.remaining);
});
