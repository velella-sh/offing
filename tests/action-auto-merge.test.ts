import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

import { autoMergeRefusal, contributingFixers, type AutoMergeEvidence } from "../src/action-auto-merge.js";
import { publishFixPullRequest, type FixPullRequestTarget } from "../src/action-fix-pr.js";
import { validateConfig } from "../src/config.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";

const roots: string[] = [];
after(() => Promise.all(roots.map((root) => rm(root, { recursive: true, force: true }))));

async function scratch(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-auto-merge-"));
  roots.push(root);
  return root;
}

const git = (root: string, ...args: string[]) => execFileSync("git", ["-C", root, ...args], { encoding: "utf8" });

async function repository(config?: object) {
  const root = await scratch();
  await mkdir(join(root, ".github", "workflows"), { recursive: true });
  await writeFile(
    join(root, ".github", "workflows", "ci.yml"),
    "jobs:\n  test:\n    steps:\n      - uses: actions/checkout@v4\n",
  );
  if (config) await writeFile(join(root, ".offing.json"), JSON.stringify(config));
  git(root, "init", "-q", "-b", "main");
  git(root, "config", "user.email", "offing@example.com");
  git(root, "config", "user.name", "Offing test");
  git(root, "config", "core.autocrlf", "false");
  git(root, "add", ".");
  git(root, "-c", "commit.gpgsign=false", "commit", "-q", "-m", "init");
  const remote = join(await scratch(), "remote.git");
  execFileSync("git", ["init", "--bare", "-q", remote]);
  git(root, "remote", "add", "origin", remote);
  return { root, remote, result: await scanRepository(root, builtInDetectors) };
}

interface Api {
  rules?: unknown[];
  protection?: unknown;
  /** An open pull request that already has auto-merge on. */
  existing?: boolean;
  refusal?: string;
  /** `.offing.json` committed on the default branch. */
  config?: object;
}

/** Records REST paths and GraphQL operations; a merge endpoint call would fail the test. */
async function publish(api: Api, options: Partial<FixPullRequestTarget> = {}) {
  const { root, remote, result } = await repository(api.config);
  const calls: string[] = [];
  const inputs: Record<string, unknown>[] = [];
  const pull = { number: 7, node_id: "PR_7", state: "open", head: { ref: "offing/fixes" }, auto_merge: {} };
  const realFetch = globalThis.fetch;
  globalThis.fetch = (async (url: string | URL | Request, init?: RequestInit) => {
    const { pathname } = new URL(String(url));
    const method = init?.method ?? "GET";
    assert.ok(!pathname.endsWith("/merge"), "Offing never merges a pull request itself");
    if (pathname === "/graphql") {
      const { query, variables } = JSON.parse(String(init?.body));
      const operation = /(enable|disable)PullRequestAutoMerge/.exec(query)![0];
      calls.push(operation);
      inputs.push(variables.input);
      if (api.refusal) return Response.json({ errors: [{ message: api.refusal }] });
      return Response.json({ data: { [operation]: { pullRequest: { number: 7 } } } });
    }
    calls.push(`${method} ${pathname}`);
    if (pathname === "/repos/o/r/pulls") {
      return Response.json(method === "GET" ? (api.existing ? [pull] : []) : { ...pull, auto_merge: null });
    }
    if (pathname === "/repos/o/r/rules/branches/main") return Response.json(api.rules ?? []);
    if (pathname === "/repos/o/r/branches/main") return Response.json({ protection: api.protection });
    if (pathname === "/repos/o/r") return Response.json({ allow_squash_merge: false, allow_merge_commit: true });
    return Response.json({});
  }) as typeof fetch;
  const pushed = () => git(remote, "for-each-ref", "--format=%(objectname)", "refs/heads/offing/fixes").trim();
  try {
    const done = await publishFixPullRequest(result, {
      root,
      repository: "o/r",
      token: "t",
      baseBranch: "main",
      autoMerge: ["github-actions-uses"],
      ...options,
    });
    return { done, calls, inputs, head: pushed() };
  } catch (error) {
    assert.equal(pushed(), "", "nothing is pushed when auto-merge cannot be turned off");
    throw error;
  } finally {
    globalThis.fetch = realFetch;
  }
}

const CHECKS = [{ type: "required_status_checks" }];

test("a verified, allowed change with a required check turns auto-merge on for the pushed commit", async () => {
  const { done, inputs, head } = await publish({ rules: CHECKS });
  assert.equal(done.autoMerge?.enabled, true);
  assert.deepEqual(inputs, [{ pullRequestId: "PR_7", expectedHeadOid: head, mergeMethod: "MERGE" }]);
});

test("classic branch protection with a required check counts too", async () => {
  const protection = { enabled: true, required_status_checks: { enforcement_level: "everyone", contexts: ["test"] } };
  assert.equal((await publish({ protection })).done.autoMerge?.enabled, true);
});

test("without a required check, red tests could not stop a merge, so auto-merge stays off", async () => {
  const unprotected = [
    undefined,
    { enabled: false, required_status_checks: { enforcement_level: "off", contexts: ["test"] } },
    { enabled: true, required_status_checks: { enforcement_level: "everyone", contexts: [] } },
  ];
  for (const protection of unprotected) {
    const { done, calls } = await publish({ protection, rules: [{ type: "pull_request" }] });
    assert.equal(done.autoMerge?.enabled, false);
    assert.match(done.autoMerge?.reason ?? "", /no required status check/);
    assert.ok(!calls.includes("enablePullRequestAutoMerge"));
  }
});

test("a change outside the allow list is never auto-merged, and an empty list changes nothing", async () => {
  const outside = await publish({ rules: CHECKS }, { autoMerge: ["runtime-pins"] });
  assert.equal(outside.done.autoMerge?.enabled, false);
  assert.ok(!outside.calls.includes("enablePullRequestAutoMerge"));
  const off = await publish({ rules: CHECKS }, { autoMerge: [] });
  assert.equal(off.done.autoMerge, undefined);
  assert.deepEqual(off.calls, ["GET /repos/o/r/pulls", "POST /repos/o/r/pulls"]);
});

test("outside pullRequests.window an open pull request is refreshed but not set to merge", async () => {
  const names = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
  // Three days away, so the run cannot drift into the window.
  const config = { pullRequests: { window: { days: [names[(new Date().getUTCDay() + 3) % 7]] } } };
  const { done, calls } = await publish({ rules: CHECKS, existing: true, config });
  assert.equal(done.autoMerge?.enabled, false);
  assert.match(done.autoMerge?.reason ?? "", /outside pullRequests\.window/);
  assert.ok(calls.includes("disablePullRequestAutoMerge"));
  assert.ok(!calls.includes("enablePullRequestAutoMerge"));
});

test("GitHub refusing auto-merge keeps the pull request and reports why", async () => {
  const { done } = await publish({ rules: CHECKS, refusal: "Auto merge is not allowed for this repository" });
  assert.equal(done.status, "opened");
  assert.deepEqual(done.autoMerge, { enabled: false, reason: "Auto merge is not allowed for this repository" });
});

test("auto-merge on an existing pull request is turned off before new content is pushed", async () => {
  const { calls } = await publish({ existing: true }, { autoMerge: [] });
  assert.deepEqual(calls, ["GET /repos/o/r/pulls", "disablePullRequestAutoMerge", "PATCH /repos/o/r/pulls/7"]);
  await assert.rejects(publish({ existing: true, refusal: "no" }), /no/);
});

test("a missing or failed receipt refuses", () => {
  const good: AutoMergeEvidence = {
    verification: {
      before: { commit: "a".repeat(40) },
      after: { commit: "b".repeat(40) },
      resolved: [{}],
      verdict: "passed",
    } as AutoMergeEvidence["verification"],
    head: "b".repeat(40),
    fixers: ["runtime-pins"],
  };
  const refusal = (change: Partial<AutoMergeEvidence["verification"]>, evidence: Partial<AutoMergeEvidence> = {}) =>
    autoMergeRefusal(["runtime-pins"], { ...good, ...evidence, verification: { ...good.verification, ...change } });
  assert.equal(refusal({}), undefined);
  assert.match(refusal({ verdict: "failed" }) ?? "", /verdict/);
  assert.match(refusal({ resolved: [] }) ?? "", /resolves no finding/);
  assert.match(refusal({ before: { ...good.verification.before, commit: null } }) ?? "", /commits/);
  assert.match(refusal({}, { head: "c".repeat(40) }) ?? "", /pushed commit/);
  assert.match(refusal({}, { fixers: [] }) ?? "", /allow list/);
});

test("a patch that merged a fixer outside the list is caught by replanning", async () => {
  const patch = { fixer: "node-renames", path: "a.js", diff: "both edits" };
  const fixers = await contributingFixers({ patches: [patch], refusals: [] }, ["node-renames"], async () => ({
    patches: [{ ...patch, diff: "one edit" }],
    refusals: [],
  }));
  assert.equal(fixers.length, 2);
});

test("autoMerge is read from .offing.json and rejects a wrong shape", () => {
  assert.deepEqual(validateConfig({ autoMerge: ["runtime-pins"] }).autoMerge, ["runtime-pins"]);
  assert.equal(validateConfig({}).autoMerge, undefined);
  assert.throws(() => validateConfig({ autoMerge: true }), /Invalid autoMerge/);
});
