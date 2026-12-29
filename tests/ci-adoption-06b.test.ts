import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test, type TestContext } from "node:test";

import type { InstallationChoice } from "../src/ci-adoption/contracts.js";
import { writeWorkflowEdit } from "../src/ci-adoption/files.js";
import { installationPath, planInstallation } from "../src/ci-adoption/index.js";
import { jobTarget } from "../src/ci-adoption/step.js";
import { renderInstallation } from "../src/ci-adoption/workflow.js";

const path = ".github/workflows/ci.yml";
const job = { path, job: "test" };
const pin = "velella-sh/offing@d2b8f705353ef7b9d64d9c03c4b43c4c8c9009cf";
const source = `name: CI
on:
  pull_request:
    paths: [services/**]
  push:
permissions:
  contents: read
jobs:
  test:
    name: Unit tests
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          path: app
          fetch-depth: 0
      - run: |
          npm test
  # kept comment
  other:
    runs-on: ubuntu-latest
    steps:
      - run: echo ok
`;

async function repository(t: TestContext, files: Record<string, string>) {
  const root = await mkdtemp(join(tmpdir(), "offing-06b-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  await mkdir(join(root, ".github/workflows"), { recursive: true });
  for (const [file, text] of Object.entries(files)) {
    await mkdir(join(root, file, ".."), { recursive: true });
    await writeFile(join(root, file), text);
  }
  return root;
}

async function apply(root: string, mode: InstallationChoice, target = job) {
  const plan = await planInstallation(root, mode, { job: target });
  assert.equal(plan.status, "ready", plan.status === "ready" ? "" : plan.reason);
  if (plan.status === "ready") await writeWorkflowEdit(root, plan.edit);
  return readFile(join(root, path), "utf8");
}

test("the standalone workflow snapshot is read-only and pinned", () => {
  assert.equal(
    renderInstallation("protect").replace(/^.*\n/u, ""),
    `name: Offing
on:
  - pull_request
permissions:
  contents: read
jobs:
  lifecycle:
    runs-on: ubuntu-latest
    timeout-minutes: 15
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7
        with:
          persist-credentials: false
          fetch-depth: 0
      - uses: ${pin} # v0.1.7
        with:
          mode: diff
          fail-on-severity: high
`,
  );
});

for (const eol of ["\n", "\r\n"]) {
  test(`a step joins an existing job and removal restores its bytes (${JSON.stringify(eol)})`, async (t) => {
    const original = source.replaceAll("\n", eol);
    const root = await repository(t, { [path]: original });
    const observed = await apply(root, "observe");
    assert.equal(
      observed.replaceAll(eol, "\n").replace(/v1 [a-f\d]{64}/u, "v1 HASH"),
      source.replace(
        "          npm test\n",
        `          npm test
      # Offing managed step v1 HASH
      - uses: ${pin} # v0.1.7
        if: github.event_name == 'pull_request'
        with:
          path: app
          mode: diff
          fail-on-severity: none
      # Offing managed step end
`,
      ),
    );
    // Re-applying is neutral, with or without naming the job.
    assert.equal((await planInstallation(root, "observe")).status, "unchanged");
    assert.equal((await planInstallation(root, "observe", { job })).status, "unchanged");
    await mkdir(join(root, "app"));
    await writeFile(join(root, "app/.offing-baseline.json"), "{}");
    const enforced = await apply(root, "enforce");
    assert.match(enforced, /mode: scan/u);
    assert.match(enforced, /baseline: .offing-baseline.json/u);
    assert.doesNotMatch(enforced, /if: github/u);
    assert.equal(await apply(root, "remove"), original);
  });
}

test("an edited block or a stale base stops without writing", async (t) => {
  const root = await repository(t, { [path]: source });
  const stale = await planInstallation(root, "observe", { job });
  const owned = await apply(root, "observe");
  assert.equal(stale.status, "ready");
  if (stale.status === "ready") await assert.rejects(writeWorkflowEdit(root, stale.edit), /Managed file changed/u);
  const edited = owned.replace("fail-on-severity: none", "fail-on-severity: low");
  await writeFile(join(root, path), edited);
  assert.equal((await planInstallation(root, "remove")).status, "review");
  assert.equal((await planInstallation(root, "protect")).status, "review");
  assert.equal(await readFile(join(root, path), "utf8"), edited);
});

test("jobs the step cannot join without changing user settings are refused", async (t) => {
  const cases: [string, string, RegExp][] = [
    ["contents: read", "contents: write", /read-only/u],
    ["permissions:\n  contents: read\n", "", /read-only/u],
    ["          fetch-depth: 0\n", "", /fetch-depth/u],
    ["  pull_request:\n    paths: [services/**]\n", "  pull_request_target:\n", /pull_request/u],
    ["path: app", "path: ${{ matrix.dir }}", /literal/u],
    ["actions/checkout@v7", "actions/setup-node@v7", /checkout/u],
    ["  test:\n", "  renamed:\n", /steps list/u],
  ];
  for (const [from, to, reason] of cases) {
    const root = await repository(t, { [path]: source.replace(from, to) });
    const plan = await planInstallation(root, "protect", { job });
    assert.match(plan.status === "review" ? plan.reason : plan.status, reason);
  }
});

test("a strict existing setup, shared callers and unknown topology are never replaced", async (t) => {
  const strict = source.replace("      - run: |\n          npm test\n", "      - uses: velella-sh/offing@v1\n");
  for (const [workflow, reason] of [
    [strict, /direct/u],
    ["on: push\njobs:\n  a:\n    uses: velella-sh/offing/.github/workflows/offing-reusable.yml@v1\n", /shared/u],
    ["on: push\njobs:\n  a:\n    uses: example/ci/.github/workflows/ci.yml@v1\n", /unknown/u],
  ] as const) {
    const root = await repository(t, { [path]: workflow });
    for (const options of [{}, { job }]) {
      const plan = await planInstallation(root, "observe", options);
      assert.match(plan.status === "review" ? plan.reason : plan.status, reason);
    }
  }
});

test("enforce keeps a monorepo scope and uses the baseline inside it", async (t) => {
  const root = await repository(t, {
    [installationPath]: renderInstallation("protect", { path: "services/api", paths: "packages/*" }),
    "services/api/.offing-baseline.json": "{}",
  });
  const plan = await planInstallation(root, "enforce");
  const after = plan.status === "ready" ? (plan.edit.after ?? "") : "";
  assert.match(after, /path: services\/api\n\s+paths: packages\/\*\n\s+baseline: .offing-baseline.json/u);
});

test("--job accepts only a workflow file and one job id", () => {
  assert.deepEqual(jobTarget(`${path}#test`), job);
  for (const value of [path, "ci.yml#test", `${path}#a#b`, "../x.yml#test"]) assert.equal(jobTarget(value), undefined);
});
