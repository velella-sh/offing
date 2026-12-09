import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test, type TestContext } from "node:test";
import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import type { StudyCapture } from "../tools/state-of-eol/capture.js";
import { captureStudy, targets } from "../tools/state-of-eol/capture.js";
import type { StudyLineage } from "../tools/state-of-eol/lineage.js";
import { publicStudyCapture, publicStudyLineage } from "../tools/state-of-eol/public-evidence.js";

const commit = "b".repeat(40);
const githubToken = `ghp_${"A".repeat(36)}`;
const awsKey = `AKIA${"B".repeat(16)}`;

async function scratch(t: TestContext): Promise<string> {
  const directory = await mkdtemp(join(tmpdir(), "offing-study-capture-"));
  t.after(() => rm(directory, { recursive: true, force: true }));
  return directory;
}

async function fixture(root: string): Promise<void> {
  await mkdir(join(root, ".github/workflows"), { recursive: true });
  await mkdir(join(root, "nested"), { recursive: true });
  await writeFile(
    join(root, "package.json"),
    `${JSON.stringify({ name: "fixture", version: "1.0.0", engines: { node: ">=16" } })}\n`,
  );
  await writeFile(join(root, ".nvmrc"), "16\n");
  await writeFile(join(root, "Dockerfile"), "FROM node:16-alpine\n");
  await writeFile(join(root, "action.yml"), "name: fixture\nruns:\n  using: node16\n  main: index.js\n");
  await writeFile(join(root, "nested/action.yaml"), "runs: [\n");
  await writeFile(
    join(root, ".github/workflows/ci.yml"),
    `jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/setup-node@v4
        with:
          node-version: 18.x
      - uses: actions/setup-python@v5
        with:
          python-version: "3.8"
      - uses: actions/setup-python@v5
        with:
          python-version: \${{ matrix.python }}
`,
  );
  await writeFile(join(root, ".github/workflows/notes.txt"), "not a workflow\n");
}

test("captures attributed findings, action runtimes, upgrade attempts and lineage for one scanned repository", async (t) => {
  const root = await scratch(t);
  await fixture(root);
  const report = await scanRepository(root, builtInDetectors);
  const capture = await captureStudy(report, "example/fixture", commit);

  assert.equal(capture.findings.length, report.findings.length);
  assert.ok(capture.findings.length > 0, "the fixture pins ended runtimes");
  for (const finding of capture.findings) {
    assert.ok(finding.ruleId);
    assert.ok(finding.detector);
    assert.ok(finding.location.path);
    assert.ok(finding.event === null || typeof finding.event === "string");
  }
  assert.ok(capture.findings.some(({ purl }) => purl?.startsWith("pkg:")));
  assert.deepEqual(capture.coverage, report.coverage ?? null);
  assert.equal(capture.scannerDiagnostics, report.diagnostics.length);
  assert.ok(Object.values(capture.noData).every((count) => Number.isInteger(count) && count > 0));

  const actions = new Map(capture.actions.map(({ path, runtimes }) => [path, runtimes]));
  assert.deepEqual(actions.get(".github/workflows/ci.yml"), [
    "setup-node:18",
    "setup-python:3.8",
    "setup-python:unknown",
  ]);
  assert.equal(actions.has(".github/workflows/notes.txt"), false);
  if (report.coverage?.filesRead.includes("action.yml")) assert.deepEqual(actions.get("action.yml"), ["action:node16"]);
  if (report.coverage?.filesRead.includes("nested/action.yaml")) {
    assert.deepEqual(actions.get("nested/action.yaml"), ["action:unknown"]);
  }
  const paths = capture.actions.map(({ path }) => path);
  assert.deepEqual(
    paths,
    [...paths].sort((a, b) => a.localeCompare(b, "en")),
  );

  assert.equal(capture.upgrade.length, targets.length);
  for (const [index, result] of capture.upgrade.entries()) {
    const target = targets[index];
    assert.ok(target);
    if (result.status === "failed") assert.deepEqual(result.target, target);
    else {
      assert.equal(result.report.target.runtime, target.runtime);
      assert.equal(result.report.target.version, target.version);
      assert.ok(Number.isInteger(result.report.graph.total));
    }
  }
  assert.ok(capture.lineage);
  assert.deepEqual(capture.lineage.repository, { host: "https://github.com", name: "example/fixture", commit });
  assert.ok(capture.lineage.documents.some(({ path }) => path === "Dockerfile"));
});

test("an empty repository yields no workflow observations and no findings", async (t) => {
  const root = await scratch(t);
  const report = await scanRepository(root, builtInDetectors);
  const capture = await captureStudy(report, "example/empty", commit);
  assert.deepEqual(capture.findings, []);
  assert.deepEqual(capture.actions, []);
  assert.deepEqual(capture.noData, {});
  assert.equal(capture.upgrade.length, 2);
});

function sampleCapture(): StudyCapture {
  return {
    findings: [],
    coverage: { ecosystems: [], filesRead: [], unsupportedFiles: [] },
    scannerDiagnostics: 0,
    noData: {},
    actions: [],
    upgrade: [
      {
        status: "scanned",
        report: {
          schemaVersion: "offing.upgrade.v1",
          target: { runtime: "nodejs", version: "22" },
          verdict: "blocked",
          analyzers: ["npm-lock"],
          issues: [
            {
              analyzer: "npm-lock",
              level: "blocker",
              subject: "left-pad@1.0.0",
              path: "package-lock.json",
              reason: `Registry token ${githubToken} leaked`,
              evidence: { kind: "lockfile", value: `key=${awsKey}` },
            },
          ],
          graph: { total: 1, roots: [], ungrouped: [] },
        },
      },
      { status: "failed", target: { runtime: "python", version: "3.13" } },
    ],
    lineage: {
      documents: [
        {
          kind: "dockerfile",
          path: "Dockerfile",
          declarations: [{ name: "SECRET", value: githubToken, line: 1 }],
          stages: [
            {
              name: "0",
              reference: `registry.example/${githubToken}:1`,
              resolved: `registry.example/${awsKey}:1`,
              line: 2,
              copies: [{ reference: `builder-${githubToken}`, line: 3, stage: 0 }],
              sourceLabels: [],
            },
          ],
        },
      ],
      builds: [],
      repository: { host: "https://github.com", name: "example/fixture", commit },
    },
  } as unknown as StudyCapture;
}

test("public capture evidence redacts credentials and drops Dockerfile declarations", () => {
  const original = sampleCapture();
  const result = publicStudyCapture(original);
  const text = JSON.stringify(result);
  assert.doesNotMatch(text, /ghp_A{36}/);
  assert.doesNotMatch(text, /AKIAB{16}/);
  assert.match(text, /<redacted>/);
  const [scanned, failed] = result.upgrade;
  assert.deepEqual(failed, original.upgrade[1]);
  assert.equal(scanned?.status, "scanned");
  if (scanned?.status === "scanned") {
    assert.equal(scanned.report.issues[0]?.subject, "left-pad@1.0.0");
    assert.equal(scanned.report.issues[0]?.reason, "Registry token <redacted> leaked");
    assert.equal(scanned.report.issues[0]?.evidence.kind, "lockfile");
  }
  const document = result.lineage?.documents[0];
  assert.deepEqual(document?.declarations, []);
  assert.equal(document?.stages[0]?.line, 2);
  assert.equal(document?.stages[0]?.copies[0]?.stage, 0);
  assert.equal(document?.stages[0]?.copies[0]?.reference, "builder-<redacted>");
  assert.match(JSON.stringify(original), /ghp_A{36}/, "the input is not mutated");
  assert.equal(publicStudyCapture({ ...original, lineage: null }).lineage, null);
});

test("public lineage evidence redacts chain images and optional link fields only when present", () => {
  const lineage = {
    files: [],
    chains: [
      {
        image: `ghcr.io/example/${githubToken}`,
        path: "Dockerfile",
        repository: "example/fixture",
        links: [
          {
            reference: `ghcr.io/example/${awsKey}`,
            resolvedReference: `ghcr.io/example/${githubToken}@sha256:1`,
            reason: `Pulled with ${githubToken}`,
            relationship: "from",
            parents: [],
            status: "no-data",
          },
          { reference: "alpine:3.18", relationship: "os", parents: [0], status: "supported" },
        ],
      },
    ],
  } as unknown as StudyLineage;
  const result = publicStudyLineage(lineage);
  const chain = result.chains[0];
  assert.ok(chain);
  assert.equal(chain.image, "ghcr.io/example/<redacted>");
  const [first, second] = chain.links;
  assert.equal(first?.reference, "ghcr.io/example/<redacted>");
  assert.equal(first?.resolvedReference, "ghcr.io/example/<redacted>@sha256:1");
  assert.equal(first?.reason, "Pulled with <redacted>");
  assert.equal(second?.reference, "alpine:3.18");
  assert.equal(second && "resolvedReference" in second, false);
  assert.equal(second && "reason" in second, false);
});
