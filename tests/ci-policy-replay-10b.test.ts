import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { test, type TestContext } from "node:test";

import { localHistory, remoteHistory } from "../src/policy-replay/history.js";

function git(cwd: string, ...args: string[]): string {
  return execFileSync(
    "git",
    ["-c", "user.name=Replay fixture", "-c", "user.email=replay@example.com", "-c", "commit.gpgsign=false", ...args],
    { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] },
  ).trim();
}

async function history(t: TestContext): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-replay-history-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  git(root, "init", "-q", "-b", "main");
  await writeFile(join(root, "manifest.json"), "{}");
  git(root, "add", "manifest.json");
  git(root, "commit", "-qm", "root");
  return root;
}

test("local history follows first parents and treats merges and reverts as commits", async (t) => {
  const root = await history(t);
  const initial = git(root, "rev-parse", "HEAD");
  git(root, "switch", "-qc", "topic");
  await writeFile(join(root, "manifest.json"), '{"node":18}');
  git(root, "commit", "-qam", "change (#7)");
  const topic = git(root, "rev-parse", "HEAD");
  git(root, "switch", "-q", "main");
  git(root, "merge", "--no-ff", "-qm", "merge (#7)", "topic");
  const merged = git(root, "rev-parse", "HEAD");
  git(root, "revert", "--no-edit", "-m", "1", merged);
  const { selection, samples } = localHistory(root, "HEAD", 10);
  assert.deepEqual(
    samples.map((sample) => sample.id),
    [selection.tip, merged, initial],
  );
  assert.ok(samples.every((sample) => sample.unit.kind === "commit" && sample.id !== topic));
  assert.deepEqual(samples[1], {
    id: merged,
    unit: { kind: "commit", head: merged },
    state: "ready",
    revisions: { base: initial, head: merged },
  });
  assert.equal(samples[2]?.state === "unknown" && samples[2].reason, "root-commit");
  assert.equal(localHistory(root, "HEAD", 1).samples.length, 1);
  assert.throws(() => localHistory(root, "--not-a-ref", 1), /revision|object|invalid/i);
  assert.throws(() => localHistory(root, "HEAD", 0), /positive integer/);
});

test("a shallow boundary has missing history rather than a root commit", async (t) => {
  const root = await history(t);
  git(root, "commit", "--allow-empty", "-qm", "tip");
  const shallow = join(root, "shallow");
  git(root, "clone", "-q", "--depth", "1", pathToFileURL(root).href, shallow);
  const { selection, samples } = localHistory(shallow, "HEAD", 10);
  assert.deepEqual(samples, [
    {
      id: selection.tip,
      unit: { kind: "commit", head: selection.tip },
      state: "unknown",
      reason: "missing-history",
    },
  ]);
});

test("remote acquisition is explicit and retains unknowns and exclusions in stable order", async () => {
  const selection = { kind: "remote", provider: "gitlab", repository: "group/project", last: 4 } as const;
  const base = "a".repeat(40);
  const head = "b".repeat(40);
  const samples = await remoteHistory(selection, async (request) => {
    assert.equal(request, selection);
    return [
      { number: 2, mergedAt: 20 },
      { number: 3, mergedAt: 20, base, head },
      { number: 3, mergedAt: 19, base, head },
      { number: 4, mergedAt: 18, base, head: "branch-name" },
      { number: 1, mergedAt: 10, base, head },
    ];
  });
  assert.deepEqual(
    samples.map(({ unit, state }) => [unit.kind, state]),
    [
      ["merge-request", "ready"],
      ["merge-request", "unknown"],
      ["merge-request", "excluded"],
      ["merge-request", "unknown"],
    ],
  );
  assert.deepEqual(
    samples.map((sample) => (sample.state === "ready" ? sample.revisions : sample.reason)),
    [{ base, head }, "missing-base", "duplicate-request", "missing-head"],
  );
  assert.deepEqual(
    samples.map((sample) => sample.id),
    [3, 2, 3, 4].map((n) => `gitlab:group/project#${n}`),
  );
});
