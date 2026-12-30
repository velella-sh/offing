import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

import { checkAnswer } from "../src/answer-check/index.js";
import { renderAnswerMarkdown } from "../src/answer-check/report.js";

const mixed = await readFile("tests/fixtures/ai-answer-check-03d/mixed.md", "utf8");

test("mixed answers preserve findings, line maps and independent coverage", async () => {
  const report = await checkAnswer(mixed);
  assert.deepEqual(await checkAnswer(mixed.replaceAll("\n", "\r\n")), report);
  assert.deepEqual(report.counts, { checked: 3, withFindings: 3, skipped: 1, errors: 0 });
  for (const [index, documentLine, localLine, rule] of [
    [0, 4, 1, "container.node.eol-21-and-older"],
    [1, 11, 4, "github-actions.checkout.node12"],
    [2, 15, 1, "request"],
  ] as const) {
    const findings = report.blocks[index]?.checks.flatMap((check) => check.findings);
    const finding = findings?.find((item) => item.ruleId.includes(rule));
    assert.ok(finding, JSON.stringify(findings));
    assert.equal(finding.line, documentLine);
    assert.equal(finding.localLine, localLine);
    assert.ok(finding.sources[0]?.url);
  }
  assert.equal(report.blocks[0]?.virtualPath, "containers/Dockerfile");
  assert.deepEqual(
    report.blocks[2]?.checks.map(({ outcome }) => outcome),
    ["finding", "no-data", "unsupported"],
  );
  assert.equal(report.blocks[3]?.checks[0]?.reason, "unsupported-language");
  const markdown = renderAnswerMarkdown(report);
  assert.match(markdown, /Line 11 .*github-actions\.checkout\.node12/);
  assert.match(markdown, /Line 20 .*unsupported-language/);
  assert.doesNotMatch(JSON.stringify(report) + markdown, /Private acceptance|PRIVATE_PAYLOAD|SENTINEL|npm install/);
});

test("a block evaluation error stays redacted and later blocks still run", async () => {
  const seenPaths: string[] = [];
  const report = await checkAnswer(mixed, {
    snippet: async ({ path }) => {
      seenPaths.push(path);
      throw new Error("PRIVATE_PAYLOAD");
    },
    dependency: async () => ({
      schemaVersion: "offing.check.v1",
      purl: "pkg:npm/sample",
      status: "not-affected",
      findings: [],
      message: "",
    }),
  });
  assert.deepEqual(seenPaths, ["Dockerfile", ".github/workflows/example.yml"]);
  assert.deepEqual(report.counts, { checked: 1, withFindings: 0, skipped: 1, errors: 2 });
  assert.equal(report.blocks[0]?.checks[0]?.reason, "evaluation-failed");
  assert.equal(report.blocks[2]?.checks[0]?.outcome, "checked");
  assert.doesNotMatch(JSON.stringify(report), /PRIVATE_PAYLOAD/);
});

test("coverage distinguishes historical, empty, unclosed and unsupported named blocks", async () => {
  const input = [
    "# Historical",
    "npm install request",
    "# Current",
    "~~~sh",
    "# comment only",
    "~~~",
    "```yaml file=unknown.yml",
    "name: example",
    "```",
    "```dockerfile",
    "FROM node:16",
  ].join("\n");
  const report = await checkAnswer(input);
  assert.deepEqual(
    report.blocks.map(({ checks }) => checks[0]?.reason),
    ["historical-or-negative-example", "no-recognized-command", "unsupported-virtual-file", "unclosed-fence"],
  );
  assert.equal(report.counts.skipped, 4);
});

test("one shell fence cannot bypass the answer evaluation budget", async () => {
  const commands = "npm install request@2.88.2\n".repeat(301);
  const report = await checkAnswer(`~~~sh\n${commands}~~~\n`, {
    snippet: async () => {
      throw new Error("unexpected snippet");
    },
    dependency: async () => ({
      schemaVersion: "offing.check.v1",
      purl: "pkg:npm/sample",
      status: "no-data",
      findings: [],
      message: "",
    }),
  });
  assert.equal(report.truncated, "check-limit");
  assert.equal(report.blocks[0]?.checks.length, 300);
  assert.equal(report.blocks[0]?.checks.at(-1)?.line, 301);
});
