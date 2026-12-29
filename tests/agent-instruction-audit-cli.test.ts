import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { test } from "node:test";

import type { InstructionReport } from "../src/instruction-audit/report.js";

const cli = resolve("dist/src/cli.js");
const fixture = resolve("tests/fixtures/agent-instruction-audit-02d");
const scan = (...args: string[]) =>
  spawnSync(process.execPath, [cli, "scan", ".", ...args], { cwd: fixture, encoding: "utf8" });

test("O18-02 each instruction format reports a sourced finding on its real line", async () => {
  const files = [
    ".cursor/rules/worker.mdc",
    ".github/copilot-instructions.md",
    "AGENTS.md",
    "CLAUDE.md",
    "nested/SKILL.md",
  ];
  const contents = () => Promise.all(files.map((file) => readFile(join(fixture, file), "utf8")));
  const before = await contents();
  const json = scan("--instructions", "--json");
  assert.equal(json.status, 0, json.stderr);
  const report = JSON.parse(json.stdout) as InstructionReport;
  assert.deepEqual(
    report.files.map(({ path }) => path),
    files,
  );
  const findings = report.evidence.filter(({ status }) => status === "finding");
  assert.deepEqual(
    findings.map(({ path, line }) => `${path}:${line}`),
    [
      ".cursor/rules/worker.mdc:4",
      ".github/copilot-instructions.md:9",
      "AGENTS.md:5",
      "CLAUDE.md:4",
      "nested/SKILL.md:4",
    ],
  );
  for (const finding of findings) assert.match(finding.source?.url ?? "", /^https:/);
  assert.deepEqual(
    report.evidence.filter(({ status }) => status !== "finding").map(({ line, reason }) => [line, reason]),
    [
      [3, "ambiguous-prose"],
      [6, "unsupported-command"],
      [9, "historical-or-negative-example"],
    ],
  );
  const markdown = scan("--instructions", "--format", "markdown");
  assert.equal(markdown.status, 0, markdown.stderr);
  for (const { path, line } of findings) assert.ok(markdown.stdout.includes(`${path}:${line}`));
  assert.deepEqual(await contents(), before);
});

test("the ordinary scan of the instruction fixture still passes", () => {
  const result = scan("--json");
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual((JSON.parse(result.stdout) as { findings: unknown[] }).findings, []);
});
