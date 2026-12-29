import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test, type TestContext } from "node:test";
import { parse } from "yaml";

import { createBaseline } from "../src/baseline.js";
import type { InstallationMode } from "../src/ci-adoption/contracts.js";
import { renderInstallation } from "../src/ci-adoption/workflow.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";

const image = (tag: string) => `FROM node:${tag}\n`;

/** A monorepo checkout: the base already holds an old risk in `api`. */
async function checkout(t: TestContext) {
  const root = await mkdtemp(join(tmpdir(), "offing-06e-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const git = (...args: string[]) =>
    execFileSync(
      "git",
      ["-C", root, "-c", "user.name=F", "-c", "user.email=f@example.test", "-c", "commit.gpgsign=false", ...args],
      { encoding: "utf8" },
    ).trim();
  const commit = async (name: string, tag: string) => {
    await mkdir(join(root, "packages", name), { recursive: true });
    await writeFile(join(root, "packages", name, "Dockerfile"), image(tag));
    git("add", "packages");
    git("commit", "-qm", name);
    return git("rev-parse", "HEAD");
  };
  git("init", "--quiet");
  const base = await commit("api", "16");
  return { root, commit, base };
}

/** Run the Action with exactly the inputs the installation renders for this level. */
async function run(
  root: string,
  level: InstallationMode,
  event: { base: string; head: string; fork?: boolean },
  scope: { baseline?: string; paths?: string } = { paths: "packages/*" },
) {
  const workflow = parse(renderInstallation(level, scope)) as {
    jobs: { lifecycle: { steps: { with: Record<string, unknown> }[] } };
  };
  const inputs = workflow.jobs.lifecycle.steps[1]?.with ?? {};
  const runner = join(root, ".runner");
  await mkdir(runner, { recursive: true });
  const repo = { full_name: "org/repo" };
  await writeFile(
    join(runner, "event.json"),
    JSON.stringify({
      pull_request: {
        number: 1,
        base: { sha: event.base, repo },
        head: { sha: event.head, repo: event.fork ? { full_name: "fork/repo", fork: true } : repo },
      },
    }),
  );
  const env = Object.fromEntries(
    Object.entries(inputs).map(([name, value]) => [`INPUT_${name.toUpperCase()}`, String(value)]),
  );
  const child = spawnSync(process.execPath, [resolve("dist/src/action.js")], {
    encoding: "utf8",
    env: {
      PATH: process.env.PATH,
      HOME: runner,
      GITHUB_WORKSPACE: root,
      GITHUB_EVENT_NAME: "pull_request",
      GITHUB_EVENT_PATH: join(runner, "event.json"),
      RUNNER_TEMP: runner,
      GITHUB_OUTPUT: join(runner, "outputs.txt"),
      GITHUB_STEP_SUMMARY: join(runner, "summary.md"),
      ...env,
    },
  });
  return { code: child.status, out: child.stdout + child.stderr };
}

const gate = /::error title=Offing policy gate failed::/u;

for (const fork of [false, true]) {
  test(`O18-06 levels on a ${fork ? "fork" : "same-repository"} pull request`, async (t) => {
    const { root, commit, base } = await checkout(t);
    const clean = await commit("worker", "24");
    const event = { base, head: clean, fork };
    // An old risk alone is green for Protect; Enforce sees the whole scope.
    assert.equal((await run(root, "protect", event)).code, 0);
    const full = await run(root, "enforce", event);
    assert.match(full.out, gate);
    assert.notEqual(full.code, 0);

    const head = await commit("web", "18");
    const risky = { base, head, fork };
    const observed = await run(root, "observe", risky);
    assert.equal(observed.code, 0, observed.out);
    assert.match(observed.out, /1 introduced lifecycle finding/u);
    const protect = await run(root, "protect", risky);
    assert.match(protect.out, gate);
    assert.match(protect.out, /1 introduced lifecycle finding/u);
    assert.notEqual(protect.code, 0);
  });
}

test("Enforce honors a valid baseline exception and resurfaces an expired one", async (t) => {
  const { root, base } = await checkout(t);
  const scanned = await scanRepository(root, builtInDetectors, { noCache: true });
  const event = { base, head: base };
  for (const [expires, passes] of [
    ["2999-01-01", true],
    ["2000-01-01", false],
  ] as const) {
    const baseline = createBaseline(scanned, { expires, reason: "migration window" });
    await writeFile(join(root, ".offing-baseline.json"), JSON.stringify(baseline));
    const result = await run(root, "enforce", event, { baseline: ".offing-baseline.json" });
    assert.equal(result.code === 0, passes, result.out);
  }
});

test("a tool error is distinct from a policy failure at every level", async (t) => {
  const { root, base } = await checkout(t);
  for (const level of ["observe", "protect", "enforce"] as const) {
    await writeFile(join(root, ".offing.json"), level === "enforce" ? "{" : "{}");
    const result = await run(root, level, { base: "f".repeat(40), head: base });
    assert.notEqual(result.code, 0);
    assert.match(result.out, /::error/u);
    assert.doesNotMatch(result.out, gate);
  }
});
