import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import type { EventRefs } from "../src/ci-gate/context.js";
import { githubRefs } from "../src/ci-gate/github.js";
import { gitlabRefs } from "../src/ci-gate/gitlab.js";
import { resolveCiRange } from "../src/ci-gate/refs.js";

const generic: EventRefs = { provider: "generic", event: "explicit", base: undefined, head: undefined };
const a = "a".repeat(40);
const b = "b".repeat(40);
const c = "c".repeat(40);
const zero = "0".repeat(40);

test("provider mappings preserve distinct push, MR and combined queue ranges", () => {
  const mr = {
    CI_PIPELINE_SOURCE: "merge_request_event",
    CI_COMMIT_SHA: c,
    CI_MERGE_REQUEST_DIFF_BASE_SHA: a,
    CI_MERGE_REQUEST_TARGET_BRANCH_SHA: b,
    CI_MERGE_REQUEST_PIPELINE_BASE_SHA: a,
  };
  for (const [eventType, event, base] of [
    ["detached", "merge-request", a],
    ["merged_result", "merged-result", a],
    ["merge_train", "merge-train", b],
    ["unknown", "unsupported", undefined],
  ]) {
    assert.deepEqual(gitlabRefs({ ...mr, CI_MERGE_REQUEST_EVENT_TYPE: eventType }), {
      provider: "gitlab",
      event,
      base,
      head: c,
    });
  }
  assert.equal(
    gitlabRefs({ ...mr, CI_MERGE_REQUEST_EVENT_TYPE: "merged_result", CI_MERGE_REQUEST_PIPELINE_BASE_SHA: "" }).base,
    b,
  );
  assert.equal(gitlabRefs({ CI_PIPELINE_SOURCE: "push", CI_COMMIT_BEFORE_SHA: a, CI_COMMIT_SHA: b }).event, "push");
  assert.equal(gitlabRefs({ CI_PIPELINE_SOURCE: "schedule" }).event, "unsupported");

  const pr = {
    base: { sha: a, repo: { full_name: "owner/original" } },
    head: { sha: b, repo: { full_name: "fork/copy" } },
  };
  assert.deepEqual(githubRefs("pull_request", { pull_request: pr }), {
    provider: "github",
    event: "fork-pull-request",
    base: a,
    head: b,
  });
  assert.equal(githubRefs("pull_request", { pull_request: { ...pr, head: pr.base } }).event, "pull-request");
  assert.equal(githubRefs("merge_group", { merge_group: { base_sha: a, head_sha: b } }).event, "merge-group");
  assert.equal(githubRefs("push", { before: a, after: c, forced: true }).forced, true);
  assert.equal(githubRefs("schedule", null).event, "unsupported");
});

test("bounds history access and distinguishes unavailable, zero, deleted and conflicting commits", async (t) => {
  const tmp = await mkdtemp(join(tmpdir(), "offing-ci-refs-"));
  t.after(() => rm(tmp, { recursive: true, force: true }));
  const origin = join(tmp, "origin");
  execFileSync("git", ["init", "-q", origin]);
  const git = (...args: string[]) => execFileSync("git", args, { cwd: origin, encoding: "utf8" }).trim();
  async function commit(value: string) {
    await writeFile(join(origin, "file"), value);
    git("add", "file");
    git("-c", "user.name=Offing", "-c", "user.email=offing@example.invalid", "commit", "-qm", value);
    return git("rev-parse", "HEAD");
  }
  const base = await commit("base");
  const head = await commit("head");
  const shallow = join(tmp, "shallow");
  execFileSync("git", ["clone", "-q", "--depth=1", "--no-local", origin, shallow]);

  const push: EventRefs = { provider: "gitlab", event: "push", base, head };
  assert.deepEqual(resolveCiRange(shallow, push, {}), { kind: "inconclusive", reason: "base-unavailable" });
  assert.deepEqual(resolveCiRange(shallow, push, { historyDepth: 101 }), {
    kind: "error",
    reason: "invalid-history-depth",
  });
  assert.deepEqual(resolveCiRange(shallow, push, { base: a }), { kind: "error", reason: "conflicting-provider-ref" });
  assert.deepEqual(resolveCiRange(shallow, { ...push, head: zero }, {}), {
    kind: "inconclusive",
    reason: "deleted-ref",
  });
  assert.deepEqual(resolveCiRange(shallow, { ...push, base: zero }, {}), {
    kind: "inconclusive",
    reason: "missing-or-invalid-base",
  });
  assert.deepEqual(resolveCiRange(shallow, generic, { head: a }), { kind: "inconclusive", reason: "head-unavailable" });
  assert.deepEqual(resolveCiRange(shallow, generic, { head: "--bad" }), {
    kind: "error",
    reason: "invalid-explicit-ref",
  });
  assert.deepEqual(resolveCiRange(shallow, generic, { base, fullScan: true }), {
    kind: "error",
    reason: "full-scan-with-base",
  });
  assert.deepEqual(resolveCiRange(shallow, push, { historyDepth: 1 }), { kind: "range", base, head, forcePush: null });
  assert.deepEqual(resolveCiRange(shallow, { ...push, forced: true }, {}), {
    kind: "range",
    base,
    head,
    forcePush: true,
  });
  assert.deepEqual(resolveCiRange(shallow, generic, { fullScan: true }), { kind: "full", head });
  assert.deepEqual(resolveCiRange(origin, push, {}), { kind: "range", base, head, forcePush: false });
});
