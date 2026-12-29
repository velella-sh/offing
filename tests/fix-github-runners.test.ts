import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

import { builtInDetectors as detectors } from "../src/detectors/index.js";
import { runnerLabels } from "../src/detectors/github-actions-runners.js";
import { scanRepository } from "../src/engine/index.js";
import { applyEdits } from "../src/fix/codemods/shared/edits.js";
import { planRunnerLabels } from "../src/fix/codemods/shared/runner-labels.js";
import { githubActionsUsesFixer } from "../src/fix/github-actions.js";
import type { Finding } from "../src/domain.js";

const temporaryRoots: string[] = [];

after(async () => {
  await Promise.all(temporaryRoots.map((root) => rm(root, { recursive: true, force: true })));
});

async function repository(workflow: string): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-fix-runners-"));
  temporaryRoots.push(root);
  await mkdir(join(root, ".github", "workflows"), { recursive: true });
  await writeFile(join(root, ".github", "workflows", "ci.yml"), workflow);
  return root;
}

/** Plans with the findings of a real scan, after giving the runner rules the replacement Ebb does not name yet. */
async function fix(workflow: string, replacement = "ubuntu-24.04") {
  const result = await scanRepository(await repository(workflow), detectors);
  const findings: Finding[] = result.findings.map((finding) => ({ ...finding, replacement }));
  const reasons: string[] = [];
  const edits = await planRunnerLabels(workflow, findings, (_, reason) => reasons.push(reason));
  return { output: applyEdits(workflow, edits), reasons };
}

const job = (body: string) => `jobs:\n  build:\n${body}    steps:\n      - run: make\n`;
const strategy = (matrix: string) => job(`    runs-on: \${{ matrix.os }}\n    strategy:\n      matrix:\n${matrix}`);

test("string, list and group forms are rewritten with quotes and comments kept", async () => {
  const workflow = [
    "jobs:",
    "  one:",
    "    runs-on: ubuntu-20.04 # pinned",
    "    steps: []",
    "  two:",
    '    runs-on: ["ubuntu-20.04", large]',
    "    steps: []",
    "  three:",
    "    runs-on:",
    "      group: big",
    "      labels: 'ubuntu-20.04'",
    "    steps: []",
    "",
  ].join("\n");
  const { output, reasons } = await fix(workflow);
  assert.equal(output, workflow.replaceAll("ubuntu-20.04", "ubuntu-24.04"));
  assert.deepEqual(reasons, []);
});

test("a matrix value is a finding at its own line", () => {
  const labels = runnerLabels(strategy("        os: [ubuntu-20.04]\n"));
  assert.deepEqual(
    labels.map(({ value, line }) => [value, line]),
    [["ubuntu-20.04", 6]],
  );
});

test("matrix values, include and exclude are rewritten together", async () => {
  const workflow = strategy(
    [
      "        os: [ubuntu-20.04, windows-latest]",
      "        node: [20, 22]",
      "        include:",
      "          - os: ubuntu-20.04",
      "            node: 24",
      "        exclude:",
      "          - os: ubuntu-20.04",
      "            node: 20",
      "",
    ].join("\n"),
  );
  const { output, reasons } = await fix(workflow);
  assert.equal(output, workflow.replaceAll("ubuntu-20.04", "ubuntu-24.04"));
  assert.deepEqual(reasons, []);
});

test("a value the matrix already has is dropped, in flow and block lists", async () => {
  const flow = await fix(strategy("        os: [ubuntu-20.04, ubuntu-24.04]\n"));
  assert.equal(flow.output, strategy("        os: [ubuntu-24.04]\n"));
  const block = await fix(strategy("        os:\n          - ubuntu-24.04\n          - ubuntu-20.04\n"));
  assert.equal(block.output, strategy("        os:\n          - ubuntu-24.04\n"));
});

test("an unsure rewrite is refused with a reason and changes nothing", async () => {
  const cases = [
    strategy(
      "        os: [ubuntu-20.04, ubuntu-24.04]\n        node: [20, 22]\n        exclude:\n          - os: ubuntu-20.04\n            node: 20\n",
    ),
    strategy("        include:\n          - os: ubuntu-20.04\n          - os: ubuntu-24.04\n"),
    strategy("        os: [ubuntu-20.04]\n") + "      - if: matrix.os == 'ubuntu-20.04'\n        run: make\n",
    strategy("        os:\n          - ubuntu-24.04\n          - ubuntu-20.04 # keep\n"),
    job("    runs-on: ubuntu-${{ matrix.v }}\n    strategy:\n      matrix:\n        v: ['20.04']\n"),
  ];
  for (const workflow of cases) {
    const { output, reasons } = await fix(workflow);
    assert.equal(output, workflow);
    assert.ok(reasons.length > 0, workflow);
  }
});

test("a rule without a replacement label is refused and produces no patch", async () => {
  const result = await scanRepository(await repository(job("    runs-on: macos-15-large\n")), detectors);
  const reasons: string[] = [];
  assert.deepEqual(await githubActionsUsesFixer.plan(result, (_, reason) => reasons.push(reason)), []);
  assert.deepEqual(reasons, ["The rule names no replacement runner label."]);
});

test("declared self-hosted labels get no runner finding, also with a warm cache", async () => {
  const workflow = [
    "jobs:",
    "  own:",
    "    runs-on: [GPU-box, ubuntu-20.04]",
    "  reused:",
    "    runs-on: ubuntu-18.04",
    "  mixed:",
    "    runs-on: ${{ matrix.os }}",
    "    strategy:",
    "      matrix:",
    "        os: [self-hosted, ubuntu-18.04, ubuntu-20.04]",
    "",
  ].join("\n");
  const root = await repository(workflow);
  const lines = async () =>
    (await scanRepository(root, detectors)).findings.map(({ location }) => location.line ?? 0).sort((x, y) => x - y);
  assert.deepEqual(await lines(), [3, 5, 10, 10]);
  await writeFile(join(root, ".offing.json"), JSON.stringify({ selfHostedLabels: ["gpu-box", "ubuntu-18.04"] }));
  const result = await scanRepository(root, detectors);
  assert.deepEqual(
    result.findings.map(({ ruleId, location }) => [ruleId, location.line]),
    [["github-actions.runner.ubuntu-20-04", 10]],
  );
});
