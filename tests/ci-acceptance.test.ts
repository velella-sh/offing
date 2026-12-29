/** The 0.1.7 acceptance checks (#1882, #1883, #1884) on one repository that uses many CI systems. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, before, test } from "node:test";

import type { ScanResult } from "../src/domain.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import { planFixes, renderPatches } from "../src/fix/index.js";
import { withJobDeadlines } from "../src/job-deadlines.js";

const WORKFLOW = ".github/workflows/ci.yml";

const FILES: Record<string, string> = {
  [WORKFLOW]: `name: CI
on: push
jobs:
  build:
    runs-on: ubuntu-20.04 # build machine
    steps:
      # keep: checkout first
      - uses: actions/checkout@v3
      - uses: actions/setup-node@1e60f620b9541d16bece96c5465dc8ee9832be0b # v4.0.3
        with:
          node-version: 16
      - run: |
          nvm install 14
          docker run golang:1.18 go version
      - uses: docker://python:3.7
  mac:
    runs-on: macos-12
    steps:
      - uses: actions/create-release@v1
  win:
    runs-on: windows-2019
    steps:
      - uses: actions/upload-artifact@v3
  matrix:
    strategy:
      matrix:
        os: [ubuntu-20.04, ubuntu-24.04]
    runs-on: \${{ matrix.os }} # both
    steps:
      - uses: actions/checkout@v4
  dynamic:
    runs-on: \${{ vars.RUNNER }}
    steps:
      - run: echo hi
`,
  ".gitlab-ci.yml": "test:\n  image: node:14\n  script:\n    - npm test\n",
  ".circleci/config.yml":
    "version: 2.1\njobs:\n  test:\n    docker:\n      - image: cimg/node:14.21\n    steps:\n      - checkout\n",
  "bitbucket-pipelines.yml":
    "image: node:14\npipelines:\n  default:\n    - step:\n        script:\n          - npm test\n",
  Jenkinsfile:
    "pipeline {\n  agent { docker { image 'python:3.7' } }\n  stages { stage('t') { steps { sh 'pytest' } } }\n}\n",
  ".travis.yml": "language: node_js\nnode_js:\n  - 14\ndist: xenial\n",
  ".buildkite/pipeline.yml":
    "steps:\n  - command: npm test\n    plugins:\n      - docker#v5.0.0:\n          image: node:14\n",
  ".woodpecker.yml": "steps:\n  - name: test\n    image: golang:1.18\n",
  ".drone.yml": "kind: pipeline\ntype: docker\nsteps:\n  - name: test\n    image: python:3.7\n",
  "cloudbuild.yaml": "steps:\n  - name: node:14\n    args: [npm, test]\n",
};

let root: string;
let scanned: ScanResult;

const scan = () => scanRepository(root, builtInDetectors, { noCache: true, scannedAt: "2026-12-29T00:00:00.000Z" });
const found = (result: ScanResult) => result.findings.map(({ location }) => `${location.path}:${location.line}`).sort();

before(async () => {
  root = await mkdtemp(join(tmpdir(), "offing-ci-acceptance-"));
  for (const [path, contents] of Object.entries(FILES)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), contents);
  }
  const git = (...args: string[]) => execFileSync("git", args, { cwd: root });
  git("init", "-q");
  git("add", "-A");
  git("-c", "user.name=o", "-c", "user.email=o@example.invalid", "-c", "commit.gpgsign=false", "commit", "-qm", "base");
  scanned = await scan();
});

after(() => rm(root, { recursive: true, force: true }));

test("every CI file, runner, action and run step is a finding or is unclassified with a reason", () => {
  const lines = [5, 8, 9, 11, 13, 14, 15, 17, 19, 21, 23, 27, 30].map((line) => `${WORKFLOW}:${line}`);
  const others = [
    ".buildkite/pipeline.yml:5",
    ".circleci/config.yml:5",
    ".drone.yml:5",
    ".gitlab-ci.yml:2",
    ".travis.yml:3",
    ".travis.yml:4",
    ".woodpecker.yml:3",
    "Jenkinsfile:2",
    "bitbucket-pipelines.yml:1",
    "cloudbuild.yaml:2",
  ];
  assert.deepEqual(found(scanned), [...others, ...lines].sort());
  assert.deepEqual(
    scanned.unclassified?.references.map(({ reference }) => reference),
    ["${{ vars.RUNNER }}"],
  );
});

test("every job has a break date with its source, or says why it has none", async () => {
  const { jobs = [] } = await withJobDeadlines(scanned);
  assert.deepEqual(
    jobs.map(({ job, state, date }) => [job, state, date]),
    [
      ["build", "broken", "2023-09-11"],
      ["mac", "broken", "2024-12-03"],
      ["win", "broken", "2025-01-30"],
      ["matrix", "broken", "2025-04-15"],
      ["dynamic", "undated", undefined],
    ],
  );
  for (const job of jobs) assert.ok(job.date ? job.source?.startsWith("https://") : job.reason, job.job);
});

test("after the fix, fixed findings are gone and the file's comments stay", async () => {
  const patch = renderPatches(await planFixes(scanned));
  execFileSync("git", ["apply", "--whitespace=nowarn", "-"], { cwd: root, input: patch });
  const workflow = await readFile(join(root, WORKFLOW), "utf8");
  for (const comment of ["# build machine", "# keep: checkout first", "# v5.0.0", "# both"]) {
    assert.ok(workflow.includes(comment), comment);
  }
  const left = found(await scan()).filter((entry) => entry.startsWith(WORKFLOW));
  // The upgraded Node.js 24 has a future end date; the rest have no safe automatic fix and stay reported.
  assert.deepEqual(left, [11, 13, 14, 15, 19].map((line) => `${WORKFLOW}:${line}`).sort());
});
