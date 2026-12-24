import assert from "node:assert/strict";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { commands } from "../src/commands/index.generated.js";
import { unknownFlag } from "../src/commands/internal/unknown-flags.js";
import { runCli } from "./cli-runner.js";

test("a mistyped option is a usage error, not a silently different result", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-unknown-"));
  try {
    await writeFile(join(root, "package.json"), '{"name":"p"}');
    for (const args of [
      ["scan", root, "--bogus"],
      ["scan", root, "--kube-verison", "1.29"],
      ["scan", root, "--format=json"],
      ["baseline", root, "--bogus"],
      ["forecast", root, "--month", "3"],
      ["countdown", root, "--onse"],
      ["doctor", "--bogus"],
      ["renovate-preset", "--bogus"],
      ["dependabot-config", "--bogus"],
      ["capabilities", "--bogus"],
      ["data", "status", "--bogus"],
      ["check", "pkg:npm/request@2.88.2", "--bogus"],
    ]) {
      const { code, stderr } = await runCli(args);
      assert.equal(code, 2, args.join(" "));
      assert.match(stderr, /Unknown option: --/, args.join(" "));
    }
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("documented and shared options are still accepted", () => {
  for (const [name, ...args] of [
    ["scan", ".", "--no-cache", "--ignore", "a", "--min-support-days", "-5", "--kube-version", "1.29"],
    ["explain", "id", "--as-of", "2026-01-01", "--only", "npm"],
    ["report-issue", "id", "--output", "-"],
    ["countdown", ".", "--today", "2026-01-01", "--once"],
    ["forecast", ".", "--min-confidence=high", "--target=nodejs@24"],
    ["diff", "a..b", "--demo"], // refused by the shared gate, with its own message
  ] as [string, ...string[]][]) {
    assert.equal(unknownFlag(name, args, commands), undefined, `${name} ${args.join(" ")}`);
  }
  assert.equal(unknownFlag("scan", [".", "--output", "x"], commands), "--output");
});
