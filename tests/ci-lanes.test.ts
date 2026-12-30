import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";

import { parse } from "yaml";

interface Workflow {
  jobs: Record<string, { needs?: string[]; strategy?: { matrix: Record<string, unknown> }; steps: Step[] }>;
}

interface Step {
  name?: string;
  run?: string;
}

const load = async (name: string): Promise<Workflow> =>
  parse(await readFile(`.github/workflows/${name}.yml`, "utf8")) as Workflow;

async function ciScript(job: string, step: string): Promise<string> {
  const script = (await load("ci")).jobs[job]?.steps.find(({ name }) => name === step)?.run;
  assert.ok(script, `${job} has no step "${step}"`);
  return script;
}

// CI runs these scripts on Linux. macOS ships bash 3.2, which has no mapfile.
const lacks = (command: string): string | false =>
  process.platform === "win32" || spawnSync("bash", ["-c", `type ${command}`]).status !== 0 ? `no ${command}` : false;

test("the changes job separates Rust-only pull requests from everything else", {
  skip: lacks("mapfile"),
}, async (t) => {
  const script = await ciScript("changes", "Classify the change set");
  const root = await mkdtemp(join(tmpdir(), "offing-ci-changes-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const origin = join(root, "origin");
  const work = join(root, "work");
  const git = (cwd: string, ...args: string[]): string =>
    execFileSync(
      "git",
      ["-c", "user.name=Test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false", ...args],
      { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] },
    ).trim();
  const write = async (directory: string, file: string, text: string): Promise<void> => {
    await mkdir(dirname(join(directory, file)), { recursive: true });
    await writeFile(join(directory, file), text);
  };

  await mkdir(origin);
  git(origin, "init", "--quiet");
  await write(origin, "src/old.ts", "export const old = 1;\n");
  git(origin, "add", "-A");
  git(origin, "commit", "--quiet", "-m", "base");
  git(root, "clone", "--quiet", origin, work);

  const classify = async (
    files: string[],
    { event = "pull_request", crate = true, base = true, move = "" } = {},
  ): Promise<string> => {
    const sha = git(work, "rev-parse", "HEAD");
    if (move) {
      await mkdir(dirname(join(work, move)), { recursive: true });
      git(work, "mv", "src/old.ts", move);
    }
    for (const file of files) await write(work, file, `${event}\n`);
    git(work, "add", "-A");
    git(work, "commit", "--quiet", "--allow-empty", "-m", "change");
    // Untracked, so it never appears in the change set.
    if (crate && !files.includes("Cargo.toml")) await writeFile(join(work, "Cargo.toml"), "");
    const output = join(root, "output");
    await writeFile(output, "");
    execFileSync("bash", ["-e", "-c", script], {
      cwd: work,
      env: {
        ...process.env,
        EVENT_NAME: event,
        BASE_SHA: base ? sha : "",
        GITHUB_OUTPUT: output,
        GITHUB_STEP_SUMMARY: join(root, "summary"),
      },
      stdio: "pipe",
    });
    await rm(join(work, "Cargo.toml"), { force: true });
    git(work, "reset", "--quiet", "--hard", sha);
    const outputs = Object.fromEntries(
      (await readFile(output, "utf8"))
        .trim()
        .split("\n")
        .map((line) => line.split("=")),
    ) as Record<string, string>;
    assert.deepEqual(Object.keys(outputs).sort(), ["docs_only", "rust", "rust_only", "site"]);
    return ["docs_only", "rust_only", "rust"].filter((name) => outputs[name] === "true").join(" ");
  };

  assert.equal(await classify(["crates/offing/src/lib.rs", "rust/notes.md", "Cargo.lock"]), "rust_only rust");
  assert.equal(await classify(["Cargo.toml", "rust-toolchain.toml"]), "rust_only rust");
  assert.equal(await classify(["crates/offing/src/lib.rs", "src/cli.ts"]), "rust");
  assert.equal(await classify(["crates/offing/src/lib.rs", "docs/CLI.md"]), "rust");
  assert.equal(await classify(["src/cli.ts"]), "");
  assert.equal(await classify(["unknown/crates/lib.rs"]), "");
  assert.equal(await classify([".github/workflows/ci.yml"]), "rust");
  assert.equal(await classify(["docs/CLI.md"]), "docs_only");
  assert.equal(await classify([], { move: "crates/old.rs" }), "rust", "a file leaving src/ is a code change");
  assert.equal(await classify([]), "rust", "an empty change set runs everything");
  assert.equal(await classify(["crates/a.rs"], { base: false }), "rust", "an unknown base runs everything");
  assert.equal(await classify(["crates/a.rs"], { event: "push" }), "rust");
  assert.equal(await classify(["crates/a.rs"], { event: "merge_group" }), "rust");
  assert.equal(await classify(["crates/a.rs"], { crate: false }), "", "without a crate nothing counts as Rust");
});

test("ci-ok accepts a skip only when the event or the change set asked for it", { skip: lacks("jq") }, async () => {
  const script = await ciScript("ci-ok", "Fail when a needed job failed, was cancelled, or was skipped unasked");
  const needs = (await load("ci")).jobs["ci-ok"]?.needs ?? [];
  assert.ok(needs.length > 10);
  const code = ["check", "hook-latency", "check-cross-os"];
  const coveragePr = ["coverage-record", "coverage-pr"];
  const notPr = ["coverage", "self-scan", "perf-budget"];
  const site = ["site-budget", "docs-doctor"];
  const rustJobs = ["rust", "rust-windows"];
  const lanes: Array<[string, Record<string, string>, string[]]> = [
    ["pull_request", {}, [...notPr, ...site, ...rustJobs, "coverage-badge", "docs"]],
    ["pull_request", { rust: "true" }, [...notPr, ...site, "coverage-badge", "docs"]],
    [
      "pull_request",
      { rust_only: "true", rust: "true" },
      [...code, ...coveragePr, ...notPr, ...site, "coverage-badge", "docs"],
    ],
    ["pull_request", { docs_only: "true" }, [...code, ...coveragePr, ...notPr, ...site, ...rustJobs, "coverage-badge"]],
    ["push", { rust: "true" }, [...coveragePr, ...site, "docs"]],
    ["schedule", {}, [...coveragePr, ...site, ...rustJobs, "coverage-badge", "docs"]],
    ["merge_group", { site: "true" }, [...coveragePr, ...rustJobs, "coverage-badge", "docs"]],
  ];
  for (const [event, on, skipped] of lanes) {
    const outputs = { docs_only: "false", site: "false", rust_only: "false", rust: "false", ...on };
    const run = (results: Record<string, string>) => {
      const value = Object.fromEntries(
        needs.map((id) => [id, { result: results[id] ?? (skipped.includes(id) ? "skipped" : "success"), outputs: {} }]),
      );
      const NEEDS = JSON.stringify({ ...value, changes: { ...value.changes, outputs } });
      return spawnSync("bash", ["-e", "-c", script], {
        encoding: "utf8",
        env: { ...process.env, EVENT_NAME: event, NEEDS },
      });
    };
    const label = `${event} ${JSON.stringify(on)}`;
    const good = run({});
    assert.equal(good.status, 0, `${label}: ${good.stdout}${good.stderr}`);
    for (const id of needs) {
      for (const result of ["failure", "cancelled", ...(skipped.includes(id) ? [] : ["skipped"])]) {
        const bad = run({ [id]: result });
        assert.equal(bad.status, 1, `${label}: ${id} ${result}`);
        assert.match(bad.stdout, new RegExp(`::error::.*${id} \\(${result}\\)`));
      }
    }
  }
});

test("no pull request or push to main waits for a macOS runner", async () => {
  assert.doesNotMatch(await readFile(".github/workflows/ci.yml", "utf8"), /macos-latest|workflows\/macos\.yml/);
  const triggers = Object.keys((parse(await readFile(".github/workflows/macos.yml", "utf8")) as { on: object }).on);
  assert.deepEqual(triggers.sort(), ["schedule", "workflow_call", "workflow_dispatch"]);
  // A release measures one macOS pair; the weekly run, which launch readiness reads, measures them all.
  const matrix = (await load("first-minute")).jobs.cold?.strategy?.matrix;
  assert.deepEqual(matrix?.os, ["ubuntu-latest", "macos-latest", "windows-latest"]);
  assert.deepEqual(matrix?.node, [22, 24]);
  assert.equal(matrix?.candidate, "${{ fromJSON(inputs.candidate && '[true]' || '[false]') }}");
  assert.deepEqual(matrix?.exclude, [{ os: "macos-latest", node: 22, candidate: true }]);
});
