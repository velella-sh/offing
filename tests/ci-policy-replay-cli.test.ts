import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test, type TestContext } from "node:test";
import { fileURLToPath } from "node:url";
import { Ajv2020 } from "ajv/dist/2020.js";
import type { ReplayReport } from "../src/policy-replay/report.js";

const cli = process.env.OFFING_REPLAY_TEST_CLI ?? fileURLToPath(new URL("../src/cli.js", import.meta.url));

function git(root: string, ...args: string[]): string {
  return execFileSync(
    "git",
    ["-c", "user.name=Replay", "-c", "user.email=replay@example.com", "-c", "commit.gpgsign=false", ...args],
    { cwd: root, encoding: "utf8" },
  ).trimEnd();
}

async function repository(t: TestContext, image = false) {
  const temp = await mkdtemp(join(tmpdir(), "offing-replay-cli-"));
  t.after(() => rm(temp, { recursive: true, force: true }));
  const root = join(temp, "project");
  git(temp, "init", "-q", "-b", "main", root);
  for (const [index, node] of ["24", "24", "18", "18", "24"].entries()) {
    await writeFile(
      join(root, "package.json"),
      JSON.stringify({ name: "fixture", engines: { node }, description: String(index) }) + "\n",
    );
    if (image) await writeFile(join(root, "Dockerfile"), `FROM node:${node}-alpine\n`);
    git(root, "add", ".");
    git(root, "commit", "-qm", `sample-${index}`);
  }
  return { root, cache: join(temp, "cache"), temp };
}

function invoke(root: string, cache: string, args: string[], input?: string) {
  const result = spawnSync(process.execPath, [cli, "diff", ...args], {
    cwd: root,
    input,
    encoding: "utf8",
    env: { ...process.env, OFFING_DATA_DIR: cache, OFFING_DATA_VERSION: "bundled", OFFING_NO_CACHE: undefined },
  });
  assert.ifError(result.error);
  return result;
}

async function validator<T = unknown>(name: string) {
  const url = new URL(`../../schemas/${name}.v1.schema.json`, import.meta.url);
  return new Ajv2020().compile<T>(JSON.parse(await readFile(url, "utf8")));
}

test("O18-10 cold and warm runs agree and an unknown is outside the denominator", async (t) => {
  const { root, cache, temp } = await repository(t, true);
  const validate = await validator<ReplayReport & { comparison?: { comparable: boolean } }>("policy-replay");
  const args = ["--replay", "--last", "100", "--protect", "high,critical", "--json"];
  const status = git(root, "status", "--porcelain");
  const head = git(root, "rev-parse", "HEAD");
  const coldRun = invoke(root, cache, args);
  assert.equal(coldRun.status, 0, coldRun.stderr || coldRun.stdout);
  const cold: unknown = JSON.parse(coldRun.stdout);
  assert.ok(validate(cold), JSON.stringify(validate.errors));
  const { counts, provenance, timing } = cold.replayBenchmark;
  assert.equal(counts.evaluated, 4);
  assert.equal(counts.unknown, 1);
  assert.deepEqual(
    counts.policies.slice(0, 3).map((count: { blocked: number }) => count.blocked),
    [0, 1, 0],
  );
  assert.equal(timing.scanned, 4);
  assert.equal(timing.cacheHits, 0);
  assert.ok(provenance.ebbDataVersion);
  const file = join(temp, "cold.json");
  await writeFile(file, coldRun.stdout);
  const warmRun = invoke(root, cache, [...args, "--compare", file]);
  assert.equal(warmRun.status, 0, warmRun.stderr);
  const warm: unknown = JSON.parse(warmRun.stdout);
  assert.ok(validate(warm), JSON.stringify(validate.errors));
  assert.deepEqual(warm.replayBenchmark.counts, counts);
  assert.deepEqual(warm.replayBenchmark.provenance, provenance);
  assert.equal(warm.replayBenchmark.timing.scanned, 0);
  assert.equal(warm.replayBenchmark.timing.cacheHits, 4);
  assert.equal(warm.comparison?.comparable, true);
  assert.equal(git(root, "status", "--porcelain"), status);
  assert.equal(git(root, "rev-parse", "HEAD"), head);
});

test("incomplete replay prints the actual denominator and conflicting modes fail", async (t) => {
  const { root, cache } = await repository(t);
  const result = invoke(root, cache, ["--replay", "--json", "--budget-ms", "1"]);
  assert.equal(result.status, 3, result.stderr);
  const report = JSON.parse(result.stdout);
  assert.equal(report.replayBenchmark.stopReason, "time-budget");
  assert.equal(report.replayBenchmark.counts.evaluated, 0);
  assert.equal(report.replayBenchmark.counts.pending, 4);
  for (const args of [
    ["--replay", "--stdin"],
    ["--replay", "HEAD~1..HEAD"],
    ["--stdin", "--patch", "a", "--base", "HEAD"],
    ["--last", "2", "HEAD~1..HEAD"],
  ]) {
    assert.equal(invoke(root, cache, args).status, 2, args.join(" "));
  }
});

test("patch file, pipe and refs agree and an apply error is distinct", async (t) => {
  const { root, cache, temp } = await repository(t);
  const base = "HEAD~3";
  const tip = "HEAD~2";
  const bytes = git(root, "diff", `${base}..${tip}`) + "\n";
  const name = join(temp, "change.patch");
  await writeFile(name, bytes);
  const pipe = invoke(root, cache, ["--stdin", "--base", base, "--json"], bytes);
  const file = invoke(root, cache, ["--patch", name, "--base", base, "--json"]);
  const refs = invoke(root, cache, [`${base}..${tip}`, "--json"]);
  for (const result of [pipe, file, refs]) assert.equal(result.status, 1, result.stderr || result.stdout);
  const review = JSON.parse(pipe.stdout);
  const validate = await validator("patch-review");
  assert.ok(validate(review), JSON.stringify(validate.errors));
  assert.deepEqual(review, JSON.parse(file.stdout));
  assert.deepEqual(review.introduced, JSON.parse(refs.stdout).introduced);
  const conflict = invoke(root, cache, ["--stdin", "--base", tip, "--json"], bytes);
  assert.equal(conflict.status, 4, conflict.stderr);
  assert.equal(JSON.parse(conflict.stdout).status, "conflict");
  assert.equal(git(root, "status", "--porcelain"), "");
});

test("O18-01 a pure rename reports no new or resolved risk", async (t) => {
  const { root, cache, temp } = await repository(t);
  await writeFile(join(root, "Dockerfile"), "FROM node:16-alpine\n");
  git(root, "add", ".");
  git(root, "commit", "-qm", "image");
  git(root, "mv", "Dockerfile", "app.Dockerfile");
  const name = join(temp, "rename.patch");
  await writeFile(name, git(root, "diff", "--cached", "-M") + "\n");
  git(root, "reset", "-q", "--hard");
  const result = invoke(root, cache, ["--patch", name, "--base", "HEAD", "--json"]);
  assert.equal(result.status, 0, result.stderr || result.stdout);
  const review = JSON.parse(result.stdout);
  assert.deepEqual([review.introduced, review.fixed], [[], []]);
});
