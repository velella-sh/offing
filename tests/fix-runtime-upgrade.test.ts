import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import test from "node:test";

import { analyzeDrift } from "../src/drift/index.js";
import { renderPatches } from "../src/fix/index.js";
import { planRuntimeUpgrade, upgradeTarget } from "../src/fix/runtime-upgrade.js";

const DAY = "2026-12-23";

async function repository(files: Record<string, string>): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-upgrade-"));
  for (const [path, contents] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), contents);
  }
  execFileSync("git", ["init", "-q"], { cwd: root });
  return root;
}

async function upgrade(files: Record<string, string>, runtime: "node" | "python" | "go") {
  const root = await repository(files);
  const plan = await planRuntimeUpgrade(root, runtime, DAY);
  execFileSync("git", ["apply", "-"], { cwd: root, input: renderPatches(plan.patches) });
  const after: Record<string, string> = {};
  for (const path of Object.keys(files)) after[path] = await readFile(join(root, path), "utf8");
  const drift = await analyzeDrift(root);
  await rm(root, { recursive: true, force: true });
  return { plan, after, drift };
}

function assertNoDrift(drift: Awaited<ReturnType<typeof analyzeDrift>>): void {
  for (const runtime of drift.runtimes) {
    assert.equal(runtime.drifted, false, runtime.runtime);
    assert.deepEqual(runtime.floorConflicts, [], runtime.runtime);
    assert.equal(runtime.releases.length, 1, `${runtime.runtime}: ${runtime.releases.join(", ")}`);
  }
}

const workflow = (lines: string[]) => [...lines, ""].join("\n");

test("moves every Node.js place to one LTS line and leaves no drift", async () => {
  const { plan, after, drift } = await upgrade(
    {
      ".nvmrc": "v18.19.0",
      ".node-version": "lts/hydrogen\n",
      "package.json": `{
  "engines": { "node": ">=18" },
  "devEngines": { "runtime": { "name": "node", "version": "^20" } },
  "volta": { "node": "20.11.0" }
}
`,
      Dockerfile: "ARG NODE_VERSION=18.19\nFROM node:${NODE_VERSION}-alpine\nFROM node:20-bookworm AS build\n",
      ".github/workflows/ci.yml": workflow([
        "on: push",
        "jobs:",
        "  test:",
        "    runs-on: ubuntu-latest",
        "    strategy:",
        "      matrix:",
        "        node: [18, 20, 22]",
        "    steps:",
        "      - uses: actions/setup-node@v4",
        "        with:",
        "          node-version: ${{ matrix.node }}",
        "  block:",
        "    runs-on: ubuntu-latest",
        "    strategy:",
        "      matrix:",
        "        node:",
        "          - 18",
        "          - 20",
        "    steps:",
        "      - uses: actions/setup-node@v4",
        "        with:",
        "          node-version: ${{ matrix.node }}",
      ]),
    },
    "node",
  );
  assert.equal(plan.target, "24");
  assert.match(plan.note, /LTS/);
  assert.deepEqual(plan.refusals, []);
  assert.equal(after[".nvmrc"], "v24");
  assert.equal(after[".node-version"], "24\n");
  assert.match(after["package.json"] ?? "", /">=24".*\n.*"\^24".*\n.*"24"/);
  assert.equal(
    after.Dockerfile,
    "ARG NODE_VERSION=24\nFROM node:${NODE_VERSION}-alpine\nFROM node:24-bookworm AS build\n",
  );
  assert.match(after[".github/workflows/ci.yml"] ?? "", /node: \[24\]\n/);
  assert.match(after[".github/workflows/ci.yml"] ?? "", /node:\n {10}- 24\n {4}steps:/);
  assertNoDrift(drift);
});

test("chooses the next supported line for runtimes without LTS and says so", async () => {
  const python = await upgrade(
    {
      ".python-version": "3.9\n",
      Dockerfile: "ARG PY=3.9\nFROM python:${PY}-slim\n",
      "pyproject.toml": '[project]\nrequires-python = ">=3.9"\n',
      ".github/workflows/ci.yml": workflow([
        "on: push",
        "jobs:",
        "  test:",
        "    runs-on: ubuntu-latest",
        "    strategy:",
        "      matrix:",
        '        python: ["3.9", "3.10", "3.12"]',
        "    steps:",
        "      - uses: actions/setup-python@v5",
        "        with:",
        "          python-version: ${{ matrix.python }}",
      ]),
    },
    "python",
  );
  assert.equal(python.plan.target, "3.11");
  assert.match(python.plan.note, /no LTS line.*next supported line, 3\.11/);
  assert.equal(python.after[".python-version"], "3.11\n");
  assert.match(python.after[".github/workflows/ci.yml"] ?? "", /\["3\.11", "3\.12"\]/);
  assert.match(python.after["pyproject.toml"] ?? "", />=3\.9/);

  const go = await upgrade(
    {
      "go.mod": "module example.com/app\n\ngo 1.22\n\ntoolchain go1.22.4\n",
      Dockerfile: "FROM golang:1.22-alpine\n",
    },
    "go",
  );
  assert.equal(go.plan.target, "1.26");
  assert.match(go.after["go.mod"] ?? "", /toolchain go1\.26\.0\n/);
  assert.equal(go.after.Dockerfile, "FROM golang:1.26-alpine\n");
  assertNoDrift(go.drift);
});

test("never moves below a newer pin and reports what it cannot rewrite", async () => {
  assert.equal(await upgradeTarget("node", DAY, "23"), "24");
  assert.equal(await upgradeTarget("node", DAY, "99"), undefined);
  const { plan, after } = await upgrade(
    { ".nvmrc": "18\n", "package.json": '{ "engines": { "node": ">=18 <21" } }\n' },
    "node",
  );
  assert.equal(after[".nvmrc"], "24\n");
  assert.equal(plan.refusals.length, 1);
  assert.match(after["package.json"] ?? "", />=18 <21/);
});

test("reads an ARG that a golang FROM uses, also one that names no Go release", async () => {
  const root = await repository({ Dockerfile: "ARG GO=bookworm\nFROM golang:${GO}\n" });
  const plan = await planRuntimeUpgrade(root, "go", DAY);
  await rm(root, { recursive: true, force: true });
  assert.deepEqual(plan.patches, []);
  assert.match(plan.refusals[0]?.reason ?? "", /does not name a Go release line/);
});
