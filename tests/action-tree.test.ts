import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { scanWithActionTree, scanWithBuiltIns } from "../src/scan-builtins.js";
import { runCli } from "./cli-runner.js";

/** A GitHub API that serves `action.yml` by `owner/repo`; every ref resolves to one commit. */
function fakeGitHub(actions: Record<string, string>) {
  const requests: string[] = [];
  const real = globalThis.fetch;
  globalThis.fetch = (async (url: string) => {
    const path = new URL(url).pathname;
    requests.push(path);
    const [, , owner, repo, kind, file] = path.split("/");
    const text = actions[`${owner}/${repo}`];
    if (text !== undefined && kind === "commits") return Response.json({ sha: "a".repeat(40) });
    if (text !== undefined && file === "action.yml")
      return Response.json({ content: Buffer.from(text).toString("base64") });
    return new Response("{}", { status: 404 });
  }) as typeof fetch;
  return { requests, restore: () => (globalThis.fetch = real) };
}

const composite = (...uses: string[]): string =>
  `runs:\n  using: composite\n  steps:\n${uses.map((use) => `    - uses: ${use}\n`).join("")}`;

async function repository(uses: string): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-action-tree-"));
  await mkdir(join(root, ".github", "workflows"), { recursive: true });
  await writeFile(
    join(root, ".github", "workflows", "ci.yml"),
    `on: push\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: ${uses}\n`,
  );
  return root;
}

test("judges nested actions and runtimes, shows the path, and reuses the SHA cache", async () => {
  const root = await repository("aaa/outer@v1");
  const cacheDirectory = join(root, "cache");
  const github = fakeGitHub({
    "aaa/outer": composite("bbb/middle@v1", "missing/private@v1", "./local"),
    // The cycle back to the outer action must end.
    "bbb/middle": composite("actions/checkout@v2", "ccc/old@v1", "aaa/outer@v1"),
    "actions/checkout": "runs:\n  using: node12\n  main: index.js\n",
    "ccc/old": "runs:\n  using: node16\n  main: index.js\n",
  });
  try {
    const source = { cacheDirectory };
    const first = await scanWithActionTree(root, source);
    const nested = first.findings.filter((finding) => finding.dependencyPath);
    assert.deepEqual(nested.map((finding) => finding.dependencyPath?.join(" > ")).sort(), [
      "aaa/outer@v1 > bbb/middle@v1 > actions/checkout@v2",
      "aaa/outer@v1 > bbb/middle@v1 > ccc/old@v1",
    ]);
    assert.ok(nested.every(({ location }) => location.path.endsWith("ci.yml") && location.line === 6));
    assert.ok(nested.some(({ ruleId }) => ruleId.startsWith("github-actions.")));
    assert.ok(nested.some(({ ruleId }) => ruleId === "nodejs.runtime.legacy"));
    assert.equal(first.unclassified?.count, 1);

    github.requests.length = 0;
    const second = await scanWithActionTree(root, source);
    assert.deepEqual(second.findings, first.findings);
    assert.deepEqual(
      github.requests.filter((path) => path.includes("/contents/") && !path.includes("/missing/")),
      [],
    );

    github.requests.length = 0;
    await scanWithBuiltIns(root, { noCache: true });
    assert.deepEqual(github.requests, [], "a scan without --action-tree stays offline");
  } finally {
    github.restore();
    await rm(root, { recursive: true, force: true });
  }
});

test("stops at the depth limit and never requests a crafted reference", async () => {
  const root = await repository("aaa/a0@v1");
  const github = fakeGitHub(
    Object.fromEntries(
      Array.from({ length: 14 }, (_, index) => [
        `aaa/a${index}`,
        composite(`aaa/a${index + 1}@v1`, ...(index ? [] : ["aaa/x@../../../user?y"])),
      ]),
    ),
  );
  try {
    const result = await scanWithActionTree(root, { cacheDirectory: join(root, "cache") });
    assert.equal(result.unclassified?.count, 2);
    assert.ok(!github.requests.some((path) => path.includes("/aaa/a11/") || path.includes("/aaa/x/")));
  } finally {
    github.restore();
    await rm(root, { recursive: true, force: true });
  }
});

test("fails the scan when GitHub refuses a request, so a partial tree is never reported as whole", async () => {
  const root = await repository("aaa/outer@v1");
  const real = globalThis.fetch;
  globalThis.fetch = (async () => new Response("{}", { status: 403 })) as typeof fetch;
  try {
    await assert.rejects(scanWithActionTree(root, { cacheDirectory: join(root, "cache") }), /failed with 403/);
  } finally {
    globalThis.fetch = real;
    await rm(root, { recursive: true, force: true });
  }
});

test("the CLI takes --action-tree only for a scan of one repository", async () => {
  // A local action only, so the scan reads nothing from GitHub.
  const root = await repository("./local");
  try {
    const env = { GITHUB_TOKEN: "unused" };
    const scan = await runCli(["scan", root, "--action-tree", "--json"], { env });
    assert.equal(scan.code, 0, scan.stderr);
    const demo = await runCli(["scan", "--demo", "--action-tree"], { env });
    assert.match(demo.stderr, /--action-tree scans one repository/);
    const baseline = await runCli(["baseline", root, "--action-tree"], { env });
    assert.match(baseline.stderr, /only available for the scan command/);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
