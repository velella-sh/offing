import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { resolve } from "node:path";
import { test } from "node:test";
import { promisify } from "node:util";

// The readiness entry point checks its arguments before it reads git or makes any request, so every
// case here fails fast and offline. The process boundary is the contract: a message on stderr and exit 1.

const execute = promisify(execFile);
const tool = resolve("dist/tools/launch-readiness.js");

async function readiness(...args: string[]): Promise<{ code: number; stdout: string; stderr: string }> {
  try {
    const { stdout, stderr } = await execute(process.execPath, [tool, ...args], { encoding: "utf8" });
    return { code: 0, stdout, stderr };
  } catch (error) {
    const failed = error as { code: number; stdout: string; stderr: string };
    return { code: failed.code, stdout: failed.stdout, stderr: failed.stderr };
  }
}

test("launch readiness refuses a missing or malformed milestone, site evidence, or version", async () => {
  const cases: [string[], string][] = [
    [[], "Pass the current GitHub milestone number as --milestone."],
    [["--milestone", "0"], "Pass the current GitHub milestone number as --milestone."],
    [["--milestone", "v3"], "Pass the current GitHub milestone number as --milestone."],
    [["--milestone", "12", "--site-dir", "site"], "Pass --site-dir and its numeric --site-run together."],
    [["--milestone", "12", "--site-run", "77"], "Pass --site-dir and its numeric --site-run together."],
    [
      ["--milestone", "12", "--site-dir", "site", "--site-run", "latest"],
      "Pass --site-dir and its numeric --site-run together.",
    ],
    [["--milestone", "12", "--version", "v1.2.3"], "Pass an exact release --version without the v prefix."],
    [["--milestone", "12", "--version", "1.2"], "Pass an exact release --version without the v prefix."],
  ];
  const results = await Promise.all(cases.map(([args]) => readiness(...args)));
  for (const [index, [args, message]] of cases.entries()) {
    const result = results[index];
    assert.ok(result);
    assert.equal(result.code, 1, args.join(" "));
    assert.equal(result.stdout, "", args.join(" "));
    assert.equal(result.stderr.trim(), message, args.join(" "));
  }
});

test("launch readiness rejects an unknown flag before doing any work", async () => {
  const result = await readiness("--milestone", "12", "--publish");
  assert.equal(result.code, 1);
  assert.match(result.stderr, /Unknown option '--publish'/);
});
