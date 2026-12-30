import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { test, type TestContext } from "node:test";

import type { EventRefs } from "../src/ci-gate/context.js";
import { fetchCiRefs } from "../src/ci-incremental-review/refs.js";
import { temporaryGitRepository } from "./helpers/incremental-repository.js";

async function shallowPair(context: TestContext) {
  const source = await temporaryGitRepository(context);
  const base = await source.commit({ a: "1" });
  await source.commit({ a: "2" });
  const head = await source.commit({ a: "3" });
  const clone = await mkdtemp(join(tmpdir(), "offing-shallow-"));
  context.after(() => rm(clone, { recursive: true, force: true }));
  execFileSync("git", ["clone", "-q", "--depth", "1", pathToFileURL(source.root).href, clone]);
  const git = (...args: string[]) => execFileSync("git", args, { cwd: clone, encoding: "utf8" }).trim();
  return { clone, git, base, head };
}

const event = (kind: EventRefs["event"], base: string, head: string): EventRefs => ({
  provider: "github",
  event: kind,
  base,
  head,
});

test("a shallow detached clone recovers only the named base, without unshallowing", async (context) => {
  const { clone, git, base, head } = await shallowPair(context);
  git("checkout", "-q", "--detach");
  const offline = fetchCiRefs(clone, event("merge-group", base, head), {});
  assert.deepEqual(
    [offline.range.kind, offline.attempts, offline.missing],
    ["inconclusive", 1, "base"],
    "without a fetch depth nothing is fetched",
  );
  const fetched = fetchCiRefs(clone, event("merge-group", base, head), { historyDepth: 1 });
  assert.deepEqual([fetched.range.kind, fetched.attempts], ["range", 1]);
  assert.equal(git("rev-parse", "--is-shallow-repository"), "true");
  assert.equal(git("rev-list", "--all", "--count"), "1", "the commit between base and head stays unfetched");
  const present = fetchCiRefs(clone, event("pull-request", base, head), {});
  assert.deepEqual([present.range.kind, present.missing], ["range", undefined]);
});

test("an unrecoverable base stops at the attempt and time budget", async (context) => {
  const { clone, base, head } = await shallowPair(context);
  const absent = "1".repeat(40);
  const run = (options: { attempts?: number; budgetMs?: number }) =>
    fetchCiRefs(clone, event("push", absent, head), { historyDepth: 1, ...options });
  assert.deepEqual([run({}).attempts, run({}).missing], [2, "base"]);
  assert.equal(run({ attempts: 99 }).attempts, 3);
  assert.equal(run({ budgetMs: 0 }).attempts, 1);
  assert.equal(fetchCiRefs(clone, event("push", base, absent), { historyDepth: 1 }).missing, "head");
});
