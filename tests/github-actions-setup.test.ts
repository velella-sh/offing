import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { githubActionsDetector } from "../src/detectors/github-actions.js";

async function analyze(steps: string) {
  const root = await mkdtemp(join(tmpdir(), "offing-setup-"));
  try {
    await mkdir(join(root, ".github", "workflows"), { recursive: true });
    await writeFile(join(root, ".github", "workflows", "ci.yml"), `jobs:\n  test:\n    steps:\n${steps}`);
    const result = await githubActionsDetector.analyze({ root });
    // Old major tags of these actions also report their own retired Node.js runtime.
    return { ...result, findings: result.findings.filter((finding) => !finding.ruleId.startsWith("github-actions.")) };
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

const step = (uses: string, input: string) => `      - uses: ${uses}\n        with:\n          ${input}\n`;

const CASES: Array<[uses: string, key: string, ended: string[], clean: string, rule: string]> = [
  ["actions/setup-go@v5", "go-version", ["'1.21'", "1.20.x"], "'1.99'", "go.runtime."],
  ["actions/setup-java@v4", "java-version", ["'10'", "9.0.4+11", "19-ea"], "'21'", "java.jdk."],
  ["ruby/setup-ruby@v1", "ruby-version", ["'2.7'", "ruby-3.0.6"], "'3.4'", "ruby.runtime."],
  ["shivammathur/setup-php@v2", "php-version", ["'7.4'", "8.0"], "'8.9'", "php.runtime."],
  ["erlef/setup-beam@v1", "elixir-version", ["'1.14'", "v1.15.7"], "'1.99'", "elixir.runtime."],
  ["erlef/setup-beam@v1", "otp-version", ["'25'", "OTP-24.3.4.2"], "'99'", "elixir.erlang."],
  ["oven-sh/setup-bun@v2", "bun-version", ["1.0.36", "0.8.1"], "1.99.0", "deno.bun.runtime."],
  ["denoland/setup-deno@v2", "deno-version", ["v1.x", "1.40.0"], "v2.99.0", "deno.runtime."],
];

for (const [uses, key, ended, clean, rule] of CASES) {
  test(`${uses} ${key}: reports an end-of-life pin and leaves a supported one alone`, async () => {
    for (const value of ended) {
      const { findings } = await analyze(step(uses, `${key}: ${value}`));
      assert.equal(findings.length, 1, value);
      assert.ok(findings[0]?.ruleId.startsWith(rule), findings[0]?.ruleId);
      assert.equal(findings[0]?.location.line, 6);
    }
    assert.deepEqual((await analyze(step(uses, `${key}: ${clean}`))).findings, []);
  });
}

test("setup pins follow a matrix list and a block of versions, one finding per line", async () => {
  const matrix = await analyze(
    `${step("actions/setup-go@v5", "go-version: ${{ matrix.go }}")}    strategy:\n      matrix:\n        go: ['1.21', '1.99']\n`,
  );
  assert.equal(matrix.findings.length, 1);
  const block = await analyze(step("actions/setup-java@v4", "java-version: |\n            10\n            21"));
  assert.deepEqual(
    block.findings.map((finding) => finding.location.line),
    [7],
  );
});

test("setup pins that cannot be read are unclassified, and version-file inputs are skipped", async () => {
  const { findings, unclassified } = await analyze(
    step("actions/setup-go@v5", "go-version: stable") +
      step("denoland/setup-deno@v2", "deno-version: ${{ inputs.deno }}") +
      step("actions/setup-go@v5", "go-version: '1'") +
      step("ruby/setup-ruby@v1", "ruby-version: .ruby-version"),
  );
  assert.deepEqual(findings, []);
  assert.deepEqual(
    unclassified?.map((entry) => entry.reference),
    ["go-version: stable", "go-version: 1", "deno-version: ${{ inputs.deno }}"],
  );
});
