import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { fixtureCommit, fixtureGit, fixtureRoot } from "./upgrade-completeness-fixture.js";

const action = resolve(process.env.OFFING_CANDIDATE_ACTION ?? "dist/src/action.js");
const workflow = (node: string, checkout: string) =>
  `name: Test\non: pull_request\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/setup-node@${node}\n      - uses: actions/checkout@${checkout}\n`;

interface CandidateOptions {
  malformedPayload?: boolean;
  exit?: number;
  env?: NodeJS.ProcessEnv;
}

async function candidate(
  root: string,
  event: string,
  payload: unknown,
  sha: string,
  review: boolean,
  options: CandidateOptions = {},
) {
  const runner = join(root, ".runner");
  await mkdir(runner, { recursive: true });
  const eventPath = join(runner, "event.json");
  const summary = join(runner, "summary.md");
  const requests = join(runner, "requests");
  const hook = join(runner, "no-network.mjs");
  await writeFile(eventPath, options.malformedPayload ? "{" : JSON.stringify(payload));
  await writeFile(summary, "");
  await writeFile(requests, "");
  await writeFile(
    hook,
    "import { appendFileSync } from 'node:fs'; globalThis.fetch = () => { appendFileSync(process.env.TEST_REQUESTS, 'fetch\\n'); throw Error('network'); };",
  );
  const run = spawnSync(process.execPath, ["--import", pathToFileURL(hook).href, action], {
    cwd: root,
    encoding: "utf8",
    env: {
      ...process.env,
      TEST_REQUESTS: requests,
      GITHUB_WORKSPACE: root,
      RUNNER_TEMP: runner,
      INPUT_MODE: "ci",
      GITHUB_EVENT_NAME: event,
      GITHUB_EVENT_PATH: eventPath,
      GITHUB_STEP_SUMMARY: summary,
      GITHUB_SHA: sha,
      GITHUB_REPOSITORY: "example/project",
      INPUT_TODAY: "2026-12-30",
      "INPUT_CI-MODE": "protect",
      "INPUT_UPGRADE-REVIEW": String(review),
      "INPUT_PR-COMMENT": "true",
      "INPUT_SUGGEST-FIXES": "true",
      INPUT_AUTOPILOT: "true",
      INPUT_TOKEN: "fixture-read-only",
      GITHUB_OUTPUT: join(runner, "output"),
      ...options.env,
    },
  });
  assert.equal(await readFile(requests, "utf8"), "");
  assert.equal(run.status, options.exit ?? 0, run.stdout + run.stderr);
  const decision = JSON.parse(await readFile(join(runner, "offing-ci-decision.json"), "utf8"));
  delete decision.context?.provenance.evaluatedAt;
  delete decision.provenance?.evaluatedAt;
  return { decision, summary: await readFile(summary, "utf8") };
}

test("grouped PR, fork and merge queue show two upgrades and preserve Protect with review enabled", async (t) => {
  const root = await fixtureRoot(t);
  const file = join(root, ".github/workflows/ci.yml");
  await writeFile(file, workflow("v4", "v4"));
  const base = fixtureCommit(root, "base");
  fixtureGit(root, "switch", "-qc", "feature");
  await writeFile(file, workflow("v5", "v5"));
  const head = fixtureCommit(root, "grouped upgrades");
  fixtureGit(root, "switch", "-q", "destination");
  fixtureGit(root, "merge", "--no-ff", "-qm", "result", head);
  const result = fixtureGit(root, "rev-parse", "HEAD");
  for (const repo of ["example/project", "fork/project"]) {
    const payload = {
      pull_request: {
        base: { sha: base, repo: { full_name: "example/project" } },
        head: { sha: head, repo: { full_name: repo } },
      },
    };
    const plain = await candidate(root, "pull_request", payload, result, false);
    const companion = await candidate(root, "pull_request", payload, result, true);
    assert.deepEqual(companion.decision, plain.decision);
    assert.doesNotMatch(plain.summary, /Dependency upgrade verification/);
    assert.match(companion.summary, /actions\/checkout \(\.\) v4 → v5 \| 1\/1 updated/);
    assert.match(companion.summary, /actions\/setup-node \(\.\) v4 → v5 \| 1\/1 updated/);
    assert.match(companion.summary, /pull-request attribution/);
  }
  const queue = await candidate(
    root,
    "merge_group",
    { merge_group: { base_sha: base, head_sha: result } },
    result,
    true,
  );
  assert.match(queue.summary, /merge-group attribution/);
  assert.equal(queue.summary.match(/1\/1 updated/g)?.length, 2);
});

test("the Job Summary offers a patch only for an exact, resolved Actions transition", async (t) => {
  const root = await fixtureRoot(t);
  const a = join(root, ".github/workflows/ci.yml");
  const b = join(root, ".github/workflows/other.yml");
  await writeFile(a, workflow("v5", "v4"));
  await writeFile(b, workflow("v5", "v4"));
  const base = fixtureCommit(root, "base");
  fixtureGit(root, "switch", "-qc", "feature");
  await writeFile(a, workflow("v5", "v5"));
  const head = fixtureCommit(root, "partial checkout update");
  fixtureGit(root, "switch", "-q", "destination");
  fixtureGit(root, "merge", "--no-ff", "-qm", "result", head);
  const result = fixtureGit(root, "rev-parse", "HEAD");
  const payload = { pull_request: { base: { sha: base }, head: { sha: head } } };
  const reviewed = await candidate(root, "pull_request", payload, result, true);
  assert.match(reviewed.summary, /Verified patch for the pull request head/);
  assert.match(reviewed.summary, /\+.*uses: actions\/checkout@v5/);
  assert.match(await readFile(b, "utf8"), /uses: actions\/checkout@v4/);
  const unverified = await candidate(root, "pull_request", payload, head, true);
  assert.doesNotMatch(unverified.summary, /Verified patch for the pull request head/);
});

test("the upgrade summary preserves the CI error for malformed events and invalid inputs", async (t) => {
  const root = await fixtureRoot(t);
  const malformed = await candidate(root, "pull_request", {}, "", true, { malformedPayload: true, exit: 5 });
  assert.equal(malformed.decision.reason, "invalid-action-input");
  assert.match(malformed.summary, /Comparison evidence unavailable/);
  const incompatible = await candidate(root, "pull_request", {}, "", false, {
    env: { INPUT_SBOM: "input.json" },
    exit: 5,
  });
  assert.equal(incompatible.decision.reason, "incompatible-action-input");
  const invalid = await candidate(root, "pull_request", {}, "", false, {
    env: { "INPUT_CI-MODE": "invalid" },
    exit: 5,
  });
  assert.equal(invalid.decision.reason, "invalid-action-input");
});
