import assert from "node:assert/strict";
import { test } from "node:test";

import { decisionScopeKey, planAffected } from "../src/ci-incremental-review/affected.js";

const job = (uses: string) => `jobs:\n  build:\n    steps:\n      - uses: ${uses}\n`;
const repository = {
  ".github/workflows/ci.yml": job("./.github/actions/setup"),
  ".github/workflows/release.yml": "jobs:\n  call:\n    uses: ./.github/workflows/shared.yml\n",
  ".github/workflows/shared.yml":
    "on: workflow_call\njobs:\n  s:\n    steps:\n      - uses: actions/setup-node@v4\n        with: { node-version-file: .nvmrc }\n",
  ".github/workflows/other.yml": job("actions/checkout@v4"),
  ".github/actions/setup/action.yml": "runs:\n  using: composite\n  steps:\n    - uses: actions/setup-go@v5\n",
  ".nvmrc": undefined,
  "src/index.js": undefined,
};

function plan(changed: string[], head: Record<string, string | undefined> = {}, base = repository) {
  return planAffected({
    changed,
    base: new Map(Object.entries(base)),
    head: new Map(Object.entries({ ...repository, ...head })),
  });
}

function files(result: ReturnType<typeof plan>) {
  assert.equal(result.mode, "incremental");
  return result.mode === "incremental" ? result.files : [];
}

test("a local change reaches only itself", () => {
  const result = plan([".github/workflows/other.yml"]);
  assert.deepEqual(files(result), [".github/workflows/other.yml"]);
  assert.deepEqual(result.mode === "incremental" && result.jobs, [
    { workflow: ".github/workflows/other.yml", job: "build" },
  ]);
});

test("shared workflows, composites and version files lead back to dependent jobs", () => {
  const shared = plan([".nvmrc"]);
  assert.deepEqual(files(shared), [".github/workflows/release.yml", ".github/workflows/shared.yml", ".nvmrc"]);
  assert.deepEqual(shared.mode === "incremental" && shared.jobs, [
    { workflow: ".github/workflows/release.yml", job: "call" },
    { workflow: ".github/workflows/shared.yml", job: "s" },
  ]);
  const { ".github/actions/setup/action.yml": removed, ...without } = repository;
  assert.ok(removed);
  const deleted = planAffected({
    changed: [".github/actions/setup/action.yml"],
    base: new Map(Object.entries(repository)),
    head: new Map(Object.entries(without)),
  });
  assert.ok(files(deleted).includes(".github/workflows/ci.yml"), "the caller of a deleted action is affected");
});

test("a lockfile change reaches every workflow", () => {
  const lock = { ".github/workflows/actions.lock": undefined };
  assert.equal(files(plan([".github/workflows/actions.lock"], lock)).length, 7);
});

test("what the graph cannot account for is a full evaluation", () => {
  const reasons = (result: ReturnType<typeof plan>) => (result.mode === "full" ? result.reasons : []);
  const changed = [".github/workflows/other.yml"];
  assert.deepEqual(reasons(plan(["src/index.js"])), ["outside-actions-graph"]);
  assert.deepEqual(reasons(plan([".offing.json"], { ".offing.json": undefined })), [
    "outside-actions-graph",
    "repository-config",
  ]);
  const head = (contents: string) => reasons(plan(changed, { ".github/workflows/other.yml": contents }));
  assert.deepEqual(head(job("${{ matrix.action }}")), ["expression-reference"]);
  assert.deepEqual(head(job("./missing")), ["unresolved-local-reference"]);
  assert.deepEqual(head("jobs: ["), ["unreadable-workflow"]);
  assert.deepEqual(
    head("jobs:\n  a:\n    steps:\n      - uses: actions/setup-go@v5\n        with: { go-version-file: go.mod }\n"),
    ["unsupported-version-file"],
  );
});

test("content, Ebb data, Offing version, contract and policy each change the scope key", () => {
  const scope = { content: ["a", "b"], contract: "v1", offingVersion: "1", ebbDataVersion: "1", policyDigest: "p" };
  const changes = [
    { content: ["a", "c"] },
    { contract: "v2" },
    { offingVersion: "2" },
    { ebbDataVersion: "2" },
    { policyDigest: "q" },
  ];
  const keys = [scope, ...changes.map((change) => ({ ...scope, ...change }))].map(decisionScopeKey);
  assert.equal(new Set(keys).size, keys.length);
});
