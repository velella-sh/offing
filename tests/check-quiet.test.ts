import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

import { parseArgs, summarizeOutput } from "../tools/check-quiet.js";

const SCRIPT = resolve(import.meta.dirname, "../tools/check-quiet.js");

test("parseArgs defaults the log path and accepts --log", () => {
  assert.equal(parseArgs([]).logPath, resolve(tmpdir(), "offing-check.log"));
  assert.equal(parseArgs(["--log", "custom.log"]).logPath, resolve("custom.log"));
  assert.equal(parseArgs(["--log=/tmp/other.log"]).logPath, resolve("/tmp/other.log"));
  assert.throws(() => parseArgs(["--log"]), /--log needs a file path/);
  assert.throws(() => parseArgs(["--nope"]), /unknown option/);
});

test("summarizeOutput shows the final step table on success", () => {
  const output = [
    "noisy test output",
    "### Check step timing",
    "",
    "| Step | Duration | Status |",
    "| --- | ---: | --- |",
    "| `test` | 12.0s | ok |",
  ].join("\n");
  const summary = summarizeOutput(output, 0);
  assert.match(summary, /### Check step timing/);
  assert.match(summary, /\| `test` \| 12\.0s \| ok \|/);
  assert.doesNotMatch(summary, /noisy test output/);
});

test("summarizeOutput keeps failure lines bounded when output is large", () => {
  const noise = Array.from({ length: 500 }, (_, index) => `passing line ${index}`);
  const failures = Array.from({ length: 80 }, (_, index) => `Error: failing test ${index}`);
  const summary = summarizeOutput([...noise, ...failures].join("\n"), 1);
  const lines = summary.split("\n");
  assert.ok(lines.length <= 42, `summary has ${lines.length} lines`);
  assert.match(summary, /Error: failing test 0/);
  assert.match(summary, /more failure lines in the log/);
  assert.match(summary, /Error: failing test 79/);
  assert.doesNotMatch(summary, /passing line/);
});

async function sandbox(exitCode: number): Promise<{ root: string; logPath: string; fakeNpm: string }> {
  const root = await mkdtemp(join(tmpdir(), "offing-check-quiet-"));
  const fakeNpm = join(root, "npm-cli.js");
  const logPath = join(root, "logs", "check.log");
  await writeFile(
    fakeNpm,
    `process.stdout.write("noise before\\n### Check step timing\\n| Step | Duration | Status |\\n| \\\`test\\\` | 1.0s | ok |\\n");
if (${exitCode} !== 0) process.stderr.write("✖ failing test\\nError: test exited 1\\n");
process.exitCode = ${exitCode};
`,
  );
  return { root, logPath, fakeNpm };
}

function runQuiet(root: string, fakeNpm: string, logPath: string, env: Record<string, string> = {}) {
  const inherited = { ...process.env };
  delete inherited.NODE_TEST_CONTEXT;
  return spawnSync(process.execPath, [SCRIPT, "--log", logPath], {
    cwd: root,
    encoding: "utf8",
    env: { ...inherited, ...env, npm_execpath: fakeNpm },
  });
}

test("check:quiet logs everything, prints the timing table, and exits 0", async () => {
  const box = await sandbox(0);
  try {
    const result = runQuiet(box.root, box.fakeNpm, box.logPath);
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /check:quiet: passed/);
    assert.match(result.stdout, /### Check step timing/);
    assert.match(result.stdout, new RegExp(`Full log: ${box.logPath.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}`));
    assert.doesNotMatch(result.stdout, /noise before/);
    assert.match(await readFile(box.logPath, "utf8"), /noise before/);
  } finally {
    await rm(box.root, { recursive: true, force: true });
  }
});

test("check:quiet prints failure lines and keeps the failing exit code", async () => {
  const box = await sandbox(3);
  try {
    const result = runQuiet(box.root, box.fakeNpm, box.logPath);
    assert.equal(result.status, 3);
    assert.match(result.stdout, /check:quiet: failed \(exit 3\)/);
    assert.match(result.stdout, /✖ failing test/);
    assert.match(result.stdout, /Error: test exited 1/);
    assert.match(result.stdout, /Full log:/);
    assert.doesNotMatch(result.stdout, /noise before/);
    assert.match(await readFile(box.logPath, "utf8"), /noise before/);
  } finally {
    await rm(box.root, { recursive: true, force: true });
  }
});
