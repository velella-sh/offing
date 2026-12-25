import assert from "node:assert/strict";
import { test } from "node:test";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";

import { parsedClassifierLists } from "../src/detectors/python/classifiers.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import type { Finding, ScanResult } from "../src/domain.js";
import { fixers, planFixReport, pythonFixer } from "../src/fix/index.js";
import { testCases } from "../src/fix/kit/conformance.js";
import {
  causesTable,
  classifyCoverage,
  classifyFixCoverage,
  combineCauses,
  coverageTable,
} from "../tools/codemod-coverage.js";
import { applyPatches, cleanup, repository } from "./codemod-helpers.js";

const day = "2026-11-27T00:00:00.000Z";
const scan = (root: string) => scanRepository(root, builtInDetectors, { scannedAt: day, noCache: true });

function notebookFinding(path: string): Finding {
  return {
    id: `python.runtime.eol-3.9-and-older:${path}:1`,
    ruleId: "python.runtime.eol-3.9-and-older",
    detector: "python",
    title: "Python 3.9 and older are end-of-life",
    summary: "notebook kernel 3.9 includes Python 3.9.",
    severity: "high",
    confidence: "exact",
    location: { path, line: 1, jsonPointer: "/metadata/language_info/version" },
    sources: [],
  };
}

function scanOf(root: string, findings: Finding[]): ScanResult {
  return { schemaVersion: "offing.scan.v1", root, scannedAt: day, findings, diagnostics: [] };
}

for (const id of ["action-runtime", "github-actions-uses", "kubernetes", "python", "runtime-pins"]) {
  test(`${id} plans the pinned before, after and refusal cases`, async () => {
    const fixer = fixers.find((candidate) => candidate.id === id);
    assert.ok(fixer);
    const cases = await testCases(resolve("tests/fixtures/codemods", id), async (root) =>
      planFixReport(await scan(root), [fixer]),
    );
    assert.ok(cases.length >= 2);
  });
}

test("coverage attributes refused and missing patches to distinct rules", async (t) => {
  t.after(cleanup);
  const root = await repository({
    ".tool-versions": "nodejs 20.3.1\n",
    "setup.cfg": "[options]\npython_requires = >=3.9,<4\n",
    "runtime.txt": "python-3.9.2\n",
    "clock.py": "from datetime import datetime\nprint(datetime.utcnow())\n",
  });
  const result = await scan(root);
  const counts = await classifyFixCoverage(result);
  assert.deepEqual(counts.get("nodejs.runtime.eol-20"), { patched: 1, refused: 0, unfixed: 0 });
  assert.deepEqual(counts.get("python.runtime.eol-3.9-and-older"), { patched: 0, refused: 1, unfixed: 1 });
  assert.match(coverageTable(counts), /\| `python\.runtime\.eol-3\.9-and-older` \| 0 \| 1 \| 1 \|\n\| `nodejs/);
});

function notebook(version: string, source: string[] = []): string {
  return `${JSON.stringify(
    {
      cells: source.length
        ? [
            {
              cell_type: "code",
              execution_count: null,
              metadata: {},
              outputs: [],
              source,
            },
          ]
        : [],
      metadata: {
        kernelspec: { display_name: "Python 3", language: "python", name: "python3" },
        language_info: { name: "python", version },
      },
      nbformat: 4,
      nbformat_minor: 4,
    },
    null,
    1,
  )}\n`;
}

test("notebook kernel version is raised and a cell runtime declaration is refused", async (t) => {
  t.after(cleanup);
  const root = await repository({ "analysis.ipynb": notebook("3.9.5", ["%conda install python=3.9\n"]) });
  const plan = await planFixReport(await scan(root));
  assert.equal(plan.patches.length, 1);
  assert.match(plan.patches[0]?.diff ?? "", /"version": "3\.11"/);
  assert.ok(plan.refusals.some(({ reason }) => /Only the notebook kernel metadata/.test(reason)));
});

test("notebook fixer refuses unreadable and non-literal kernel metadata", async (t) => {
  t.after(cleanup);
  const root = await repository({
    "broken.ipynb": "not json\n",
    "numeric.ipynb": `${JSON.stringify({ metadata: { language_info: { name: "python", version: "three" } } })}\n`,
  });
  const plan = await planFixReport(scanOf(root, [notebookFinding("broken.ipynb"), notebookFinding("numeric.ipynb")]), [
    pythonFixer,
  ]);
  assert.equal(plan.patches.length, 0);
  assert.ok(plan.refusals.some(({ path, reason }) => path === "broken.ipynb" && /no readable metadata/.test(reason)));
  assert.ok(
    plan.refusals.some(({ path, reason }) => path === "numeric.ipynb" && /not a literal Python version/.test(reason)),
  );
});

test("notebook cell runtime without kernel metadata is refused without a patch", async (t) => {
  t.after(cleanup);
  const notebook = {
    cells: [
      {
        cell_type: "code",
        execution_count: null,
        metadata: {},
        outputs: [],
        source: ["%conda install python=3.9\n"],
      },
    ],
    metadata: {},
    nbformat: 4,
    nbformat_minor: 4,
  };
  const root = await repository({ "cell.ipynb": `${JSON.stringify(notebook)}\n` });
  const plan = await planFixReport(await scan(root));
  assert.equal(plan.patches.length, 0);
  assert.ok(plan.refusals.some(({ reason }) => /Only the notebook kernel metadata/.test(reason)));
});

test("upper-case notebook extension is fixed and a scheduled line is refused", async (t) => {
  t.after(cleanup);
  const root = await repository({
    "ANALYSIS.IPYNB": notebook("3.9.5"),
    "current.ipynb": notebook("3.11.5"),
  });
  const plan = await planFixReport(await scan(root));
  assert.deepEqual(
    plan.patches.map(({ path }) => path),
    ["ANALYSIS.IPYNB"],
  );
  assert.ok(
    plan.refusals.some(
      ({ path, reason }) => path === "current.ipynb" && /not below the supported Python line/.test(reason),
    ),
  );
});

test("coverage cause table escapes backslashes and pipes", () => {
  const table = causesTable(new Map([["a\\b | c", { findings: 1, rules: new Set(["rule"]) }]]));
  assert.equal(
    table,
    ["| Cause | Findings | Rules |", "| --- | ---: | --- |", "| a\\\\b \\| c | 1 | `rule` |"].join("\n"),
  );
});

test("deeply nested flow selector is refused without crashing", async (t) => {
  t.after(cleanup);
  const root = await repository({
    "chart/Chart.yaml": "apiVersion: v2\nname: nested\nversion: 0.1.0\n",
    "chart/templates/pdb.yaml": [
      "apiVersion: policy/v1beta1",
      "kind: PodDisruptionBudget",
      "metadata:",
      '  name: {{ include "nested.fullname" . }}',
      "spec:",
      `  selector: [${"a: ".repeat(2000)}`,
      "  maxUnavailable: 1",
      "",
    ].join("\n"),
  });
  const plan = await planFixReport(await scan(root));
  assert.equal(plan.patches.length, 0);
  assert.ok(plan.refusals.some(({ reason }) => /every pod/.test(reason)));
});

test("coverage groups transitive findings and combines causes across reports", async (t) => {
  t.after(cleanup);
  const root = await repository({
    "package.json": JSON.stringify({ dependencies: { "web-kit": "^1.0.0" } }),
    "package-lock.json": JSON.stringify({
      lockfileVersion: 3,
      packages: {
        "": { dependencies: { "web-kit": "^1.0.0" } },
        "node_modules/web-kit": { version: "1.0.0", dependencies: { request: "^2.88.0" } },
        "node_modules/request": { version: "2.88.2" },
      },
    }),
  });
  const first = (await classifyCoverage(await scan(root))).causes;
  const cause = "transitive dependency (declared only in a lockfile)";
  const row = first.get(cause);
  assert.ok(row);
  assert.ok(row.findings >= 1);
  assert.ok([...row.rules].some((id) => id.startsWith("npm.package.request.")));
  const combined = combineCauses([first, first]);
  assert.equal(combined.get(cause)?.findings, row.findings * 2);
  assert.deepEqual([...(combined.get(cause)?.rules ?? [])], [...row.rules]);
});

test("setup expressions stay unclassified and cannot produce a runtime edit", async (t) => {
  t.after(cleanup);
  const root = await repository({
    ".github/workflows/ci.yml": [
      "jobs:",
      "  test:",
      "    steps:",
      "      - uses: actions/setup-node@v5",
      "        with:",
      "          node-version: ${{ inputs.node }}",
      "      - uses: actions/setup-python@v6",
      "        with:",
      "          python-version: ${{ inputs.python }}",
      "",
    ].join("\n"),
  });
  const result = await scan(root);
  assert.deepEqual(result.unclassified?.references.map(({ component }) => component).sort(), [
    "actions/setup-node",
    "actions/setup-python",
  ]);
  assert.deepEqual(await planFixReport(result), { patches: [], refusals: [] });
});

test("new runtime and Kubernetes edits compose with existing fixes in the same file", async (t) => {
  t.after(cleanup);
  const workflow = ".github/workflows/ci.yml";
  const manifest = "manifests/mixed.yml";
  const root = await repository({
    [workflow]: [
      "jobs:",
      "  check:",
      "    runs-on: ubuntu-latest",
      "    steps:",
      "      - uses: actions/setup-node@v5",
      "        with:",
      "          node-version: 20",
      '      - run: echo "::set-output name=answer::42"',
      "",
    ].join("\n"),
    [manifest]: [
      "apiVersion: extensions/v1beta1",
      "kind: Ingress",
      "spec:",
      "  backend:",
      "    serviceName: web",
      "    servicePort: 80",
      "---",
      "apiVersion: policy/v1beta1",
      "kind: PodDisruptionBudget",
      "spec:",
      "  minAvailable: 1",
      "",
    ].join("\n"),
  });
  const plan = await planFixReport(await scan(root));
  assert.deepEqual(
    plan.patches.map(({ path }) => path),
    [workflow, manifest],
  );
  await applyPatches(root, plan.patches);
  const changedWorkflow = await readFile(join(root, workflow), "utf8");
  assert.match(changedWorkflow, /node-version: 24/);
  assert.match(changedWorkflow, /GITHUB_OUTPUT/);
  const changedManifest = await readFile(join(root, manifest), "utf8");
  assert.match(changedManifest, /defaultBackend:/);
  assert.match(changedManifest, /apiVersion: policy\/v1\n/);
  assert.deepEqual((await planFixReport(await scan(root))).patches, []);
});

test("runtime edits reject workflows carrying YAML anchors or aliases", async (t) => {
  t.after(cleanup);
  const steps =
    "jobs:\n  check:\n    steps:\n      - example-text\n      - uses: actions/setup-node@v5\n        with:\n          node-version: 20\n";
  const root = await repository({
    ".github/workflows/anchor.yml": "env: &shared {EXAMPLE: value}\n" + steps,
    ".github/workflows/alias.yml": "env: *shared\nmetadata: &shared {EXAMPLE: value}\n" + steps,
  });
  const result = await scan(root);
  const plan = await planFixReport(result);
  assert.deepEqual(plan.patches, []);
  assert.equal(plan.refusals.length, 2);
  assert.ok(plan.refusals.every(({ reason }) => /YAML anchors or aliases/.test(reason)));
});

test("classifier arrays preserve long comments containing repeated hash characters", async (t) => {
  t.after(cleanup);
  const text = [
    "[project]",
    'name = "test"',
    "classifiers = [",
    "  # " + "#".repeat(2000) + " keep this explanation",
    '  "Programming Language :: Python :: 3.9",',
    '  "Programming Language :: Python :: 3.11",',
    "  # " + "#".repeat(2000) + " keep this one too",
    "]",
    "",
  ].join("\n");
  const root = await repository({ "pyproject.toml": text });
  const result = await scan(root);
  const plan = await planFixReport(result);
  assert.equal(plan.patches.length, 1);
  await applyPatches(root, plan.patches);
  assert.equal(
    await readFile(join(root, "pyproject.toml"), "utf8"),
    text.replace('  "Programming Language :: Python :: 3.9",\n', ""),
  );
});

test("classifier entries preserve literal strings, escapes and source offsets", () => {
  const tokens = [String.raw`"Topic :: Say \"Hi\" and \\ keep going"`, "'Programming Language :: Python :: 3.11'"];
  const source = "[project]\nclassifiers = [\n  " + tokens.join(",\n  ") + "\n]\n";
  const entries = parsedClassifierLists(source).flatMap((list) => list.entries);
  assert.deepEqual(
    entries.map(({ start, end, line, text }) => [source.slice(start, end), line, text]),
    [
      [tokens[0], 3, 'Topic :: Say "Hi" and \\ keep going'],
      [tokens[1], 4, "Programming Language :: Python :: 3.11"],
    ],
  );
  assert.deepEqual(parsedClassifierLists("[project]\nclassifiers = [3.11]\n"), []);
});
