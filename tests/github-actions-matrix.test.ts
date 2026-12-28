import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import type { TestContext } from "node:test";

import { GitHubActionsDetector } from "../src/detectors/github-actions.js";

async function analyze(t: TestContext, workflow: string) {
  const root = await mkdtemp(join(tmpdir(), "offing-matrix-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  await mkdir(join(root, ".github/workflows"), { recursive: true });
  await writeFile(join(root, ".github/workflows/ci.yml"), workflow);
  const { findings, unclassified = [] } = await new GitHubActionsDetector().analyze({ root });
  return {
    findings: findings.map(({ location, summary }) => [location.line, /\(matrix: (.*)\)\. /.exec(summary)?.[1]]),
    unclassified: unclassified.map(({ location, reference }) => [location?.line, reference]),
  };
}

const job = (strategy: string, steps: string): string => `jobs:
  test:
${strategy}    steps:
${steps}`;
const setupNode = (version: string): string => `      - uses: actions/setup-node@v6
        with:
          node-version: ${version}
`;

test("include and exclude shape the combinations, and each finding names its own", async (t) => {
  const strategy = `    strategy:
      matrix:
        os: [a, b]
        node: [16, 99]
        exclude:
          - node: 16
            os: b
        include:
          - os: c
            node: 18
          - os: a
            extra: yes
`;
  const result = await analyze(t, job(strategy, setupNode("${{ matrix.node }}")));
  assert.deepEqual(result.findings, [
    [6, "os=a, node=16, extra=yes"],
    [12, "os=c, node=18"],
  ]);
  assert.deepEqual(result.unclassified, []);
});

test("a value only include adds, an object value and a partial template resolve at their own line", async (t) => {
  const strategy = `    strategy:
      matrix:
        include:
          - cfg: { node: 16 }
`;
  const result = await analyze(t, job(strategy, setupNode("${{ matrix.cfg.node }}.x")));
  assert.deepEqual(result.findings, [[6, 'cfg={"node":16}']]);
});

test("constant env is resolved from the nearest block, also through the matrix", async (t) => {
  const workflow = `env:
  NODE: 24
jobs:
  test:
    strategy:
      matrix:
        node: [16]
    env:
      NODE: \${{ matrix.node }}
    steps:
${setupNode("${{ env.NODE }}")}`;
  assert.deepEqual((await analyze(t, workflow)).findings, [[7, "node=16"]]);
});

test("what cannot be resolved is unclassified, never dropped", async (t) => {
  for (const strategy of [
    "    strategy:\n      matrix: ${{ fromJSON(needs.setup.outputs.matrix) }}\n",
    "    strategy:\n      matrix:\n        node: ${{ fromJSON(inputs.nodes) }}\n",
    "    strategy:\n      matrix:\n        other: [1]\n",
    "",
  ]) {
    const result = await analyze(t, job(strategy, setupNode("${{ matrix.node }}")));
    assert.deepEqual(result.findings, [], strategy);
    assert.equal(result.unclassified[0]?.[1], "node-version: ${{ matrix.node }}", strategy);
  }
});

test("a dynamic include keeps the static findings and reports the rest", async (t) => {
  const strategy = `    strategy:
      matrix:
        node: [16]
        include: \${{ fromJSON(inputs.more) }}
`;
  const result = await analyze(t, job(strategy, setupNode("${{ matrix.node }}")));
  assert.deepEqual(result.findings, [[5, "node=16"]]);
  assert.equal(result.unclassified.length, 1);
});

test("a matrix over GitHub's limit is not expanded", async (t) => {
  const list = `[${Array.from({ length: 30 }, (_, index) => index).join(", ")}]`;
  const strategy = `    strategy:\n      matrix:\n        node: ${list}\n        os: ${list}\n`;
  const result = await analyze(t, job(strategy, setupNode("${{ matrix.node }}")));
  assert.deepEqual(result.findings, []);
  assert.equal(result.unclassified.length, 1);
});

test("job containers follow the matrix, and an unresolved image is unclassified", async (t) => {
  const workflow = `jobs:
  test:
    strategy:
      matrix:
        node: [16]
    container: node:\${{ matrix.node }}
    services:
      db:
        image: \${{ vars.IMAGE }}
    steps: []
`;
  const result = await analyze(t, workflow);
  assert.deepEqual(result.findings, [[5, "node=16"]]);
  assert.deepEqual(result.unclassified, [[9, "${{ vars.IMAGE }}"]]);
});

test("a folded dotnet-version is one unclassified value, and exclude matches part of an object", async (t) => {
  const workflow = `jobs:
  test:
    strategy:
      matrix:
        cfg: [{ sdk: 6, lts: true }, { sdk: 7, lts: false }]
        exclude:
          - cfg: { lts: false }
    steps:
      - uses: actions/setup-dotnet@v5
        with:
          dotnet-version: >
            \${{ matrix.cfg.sdk }}
      - uses: actions/setup-dotnet@v5
        with:
          dotnet-version: \${{ matrix.cfg.sdk }}.0.x
      - uses: actions/setup-node@v6
        with:
          node-version: \${{ matrix.cfg.lts }}
`;
  const result = await analyze(t, workflow);
  assert.deepEqual(result.findings, [[5, 'cfg={"sdk":6,"lts":true}']]);
  assert.deepEqual(result.unclassified, [
    [11, "dotnet-version: ${{ matrix.cfg.sdk }}"],
    [5, "node-version: true"],
  ]);
});
