import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

import { PULL_REQUEST_TITLE, USAGE, pullRequestBody, workflowYaml } from "../tools/org-rollout.js";

// The rollout tool talks to GitHub only through the global fetch. Each run here preloads a module that
// replaces fetch with a table of canned responses and logs every request, so the whole command line
// runs offline against a fake API.

interface Reply {
  status?: number;
  /** A string is sent as is; anything else as JSON. */
  body?: unknown;
}

type Routes = Record<string, Reply>;

interface Logged {
  method: string;
  path: string;
  accept: string;
  authorization: string | null;
  body: unknown;
}

function isLogged(value: unknown): value is Logged {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof Reflect.get(value, "method") === "string" &&
    typeof Reflect.get(value, "path") === "string" &&
    typeof Reflect.get(value, "accept") === "string"
  );
}

const tool = fileURLToPath(new URL("../tools/org-rollout.js", import.meta.url));
let workspace = "";
let preload = "";

const FAKE_FETCH = `
import { appendFileSync, readFileSync } from "node:fs";
const routes = JSON.parse(readFileSync(process.env.ROLLOUT_ROUTES, "utf8"));
globalThis.fetch = async (url, init = {}) => {
  const { pathname, search } = new URL(url);
  const path = pathname + search;
  const method = init.method ?? "GET";
  appendFileSync(
    process.env.ROLLOUT_LOG,
    JSON.stringify({
      method,
      path,
      accept: init.headers.Accept,
      authorization: init.headers.Authorization ?? null,
      body: init.body === undefined ? null : JSON.parse(init.body),
    }) + "\\n",
  );
  const reply = routes[method + " " + path] ?? { status: 404, body: { message: "Not Found" } };
  const text = typeof reply.body === "string" ? reply.body : JSON.stringify(reply.body ?? null);
  return new Response(text, { status: reply.status ?? 200 });
};
`;

before(async () => {
  workspace = await mkdtemp(join(tmpdir(), "offing-org-rollout-"));
  preload = join(workspace, "fake-fetch.mjs");
  await writeFile(preload, FAKE_FETCH);
});

after(() => rm(workspace, { recursive: true, force: true }));

let runs = 0;

async function rollout(args: readonly string[], routes: Routes, token?: string) {
  runs += 1;
  const routesFile = join(workspace, `routes-${runs}.json`);
  const log = join(workspace, `log-${runs}.jsonl`);
  await writeFile(routesFile, JSON.stringify(routes));
  await writeFile(log, "");
  const env: NodeJS.ProcessEnv = { ...process.env, ROLLOUT_ROUTES: routesFile, ROLLOUT_LOG: log };
  delete env.GITHUB_TOKEN;
  delete env.GH_TOKEN;
  if (token !== undefined) env.GH_TOKEN = token;
  const result = spawnSync(process.execPath, ["--import", pathToFileURL(preload).href, tool, ...args], {
    encoding: "utf8",
    env,
  });
  const requests = (await readFile(log, "utf8"))
    .split("\n")
    .filter(Boolean)
    .map((line) => {
      const entry: unknown = JSON.parse(line);
      assert.ok(isLogged(entry), line);
      return entry;
    });
  return { status: result.status, stdout: result.stdout, stderr: result.stderr, requests };
}

const repository = (name: string, overrides: Record<string, unknown> = {}) => ({
  name,
  default_branch: "main",
  archived: false,
  fork: false,
  ...overrides,
});

const offingWorkflow = "jobs:\n  scan:\n    steps:\n      - uses: velella-sh/offing@v0.7.1\n";

test("a dry run prints the plan and the workflow and changes nothing", async () => {
  const { status, stdout, stderr, requests } = await rollout(
    ["--repos", "acme/one,acme/two", "--action-ref", "v1.2.3", "--schedule", "15 3 * * 2"],
    {
      "GET /repos/acme/one": { body: repository("acme/one") },
      "GET /repos/acme/two": { body: repository("acme/two", { default_branch: "trunk" }) },
      "GET /repos/acme/two/contents/.github/workflows": {
        body: [
          { name: "README.md", type: "file" },
          { name: "nested", type: "dir" },
          { name: "ci.yml", type: "file" },
          { name: "scan.yaml", type: "file" },
        ],
      },
      "GET /repos/acme/two/contents/.github/workflows/ci.yml": { body: "jobs: {}\n" },
      "GET /repos/acme/two/contents/.github/workflows/scan.yaml": { body: offingWorkflow },
    },
  );

  assert.equal(status, 0, stderr);
  assert.equal(stderr, "");
  assert.equal(
    stdout,
    [
      "acme/one\tpull-request",
      "acme/two\tskip\ta workflow already uses velella-sh/offing",
      "",
      "1 pull request would be opened, 1 skipped",
      "Action ref v1.2.3, branch offing/lifecycle-scan, schedule 15 3 * * 2",
      "",
      "Workflow file (.github/workflows/offing.yml):",
      workflowYaml("v1.2.3", "15 3 * * 2"),
      "Dry run: nothing was changed. Re-run with --apply to open the pull requests.",
      "",
    ].join("\n"),
  );
  // Only the workflow files with a YAML extension are read, raw, and nothing is written.
  assert.deepEqual(
    requests.map(({ method, path }) => `${method} ${path}`),
    [
      "GET /repos/acme/one",
      "GET /repos/acme/two",
      "GET /repos/acme/one/contents/.github/workflows",
      "GET /repos/acme/two/contents/.github/workflows",
      "GET /repos/acme/two/contents/.github/workflows/ci.yml",
      "GET /repos/acme/two/contents/.github/workflows/scan.yaml",
    ],
  );
  assert.equal(requests[4]?.accept, "application/vnd.github.raw");
  assert.equal(requests[0]?.accept, "application/vnd.github+json");
  assert.ok(requests.every(({ authorization }) => authorization === null));
});

test("an organization rollout pages through repositories and pins the latest release", async () => {
  const firstPage = Array.from({ length: 100 }, (_, index) =>
    repository(`acme/archived-${index}`, { archived: index > 0 }),
  );
  const { status, stdout, stderr, requests } = await rollout(["--org", "acme"], {
    "GET /repos/velella-sh/offing/releases/latest": { body: { tag_name: "v9.8.7" } },
    "GET /orgs/acme/repos?per_page=100&page=1": { body: firstPage },
    "GET /orgs/acme/repos?per_page=100&page=2": {
      body: [repository("acme/fork", { fork: true }), repository("acme/live")],
    },
  });

  assert.equal(status, 0, stderr);
  assert.match(stdout, /^acme\/archived-0\tpull-request\nacme\/live\tpull-request\n\n/);
  assert.match(stdout, /\n2 pull requests would be opened, 0 skipped\n/);
  assert.match(stdout, /Action ref v9\.8\.7, branch offing\/lifecycle-scan, schedule 0 4 \* \* 1\n/);
  assert.match(stdout, /- uses: velella-sh\/offing@v9\.8\.7\n/);
  assert.deepEqual(
    requests.slice(0, 3).map(({ path }) => path),
    [
      "/repos/velella-sh/offing/releases/latest",
      "/orgs/acme/repos?per_page=100&page=1",
      "/orgs/acme/repos?per_page=100&page=2",
    ],
  );
  assert.equal(requests.length, 5, "only the two targets have their workflows checked");
});

test("--apply needs a token before anything is written", async () => {
  const { status, stdout, stderr, requests } = await rollout(["--repos", "acme/one", "--action-ref", "v1", "--apply"], {
    "GET /repos/acme/one": { body: repository("acme/one") },
  });

  assert.equal(status, 1);
  assert.match(stdout, /acme\/one\tpull-request/);
  assert.equal(stderr, "A token (GITHUB_TOKEN or GH_TOKEN) with repository write access is needed for --apply.\n");
  assert.ok(requests.every(({ method }) => method === "GET"));
});

test("--apply creates the branch, writes the workflow, and opens one pull request per repository", async () => {
  const { status, stdout, stderr, requests } = await rollout(
    ["--repos", "acme/new,acme/rerun", "--action-ref", "v1.0.0", "--branch", "offing/test", "--apply"],
    {
      "GET /repos/acme/new": { body: repository("acme/new") },
      "GET /repos/acme/rerun": { body: repository("acme/rerun", { default_branch: "develop" }) },
      "GET /repos/acme/new/git/ref/heads/main": { body: { object: { sha: "abc123" } } },
      "POST /repos/acme/new/git/refs": { status: 201, body: { ref: "refs/heads/offing/test" } },
      "PUT /repos/acme/new/contents/.github/workflows/offing.yml": { status: 201, body: {} },
      "POST /repos/acme/new/pulls": { status: 201, body: { html_url: "https://github.com/acme/new/pull/7" } },
      // A previous run left the branch behind, so it is reused, but writing the file fails.
      "GET /repos/acme/rerun/git/ref/heads/offing/test": { body: { object: { sha: "def456" } } },
      "PUT /repos/acme/rerun/contents/.github/workflows/offing.yml": {
        status: 422,
        body: { message: "sha wasn't supplied" },
      },
    },
    "test-token",
  );

  assert.equal(status, 1);
  assert.match(stdout, /\nacme\/new\thttps:\/\/github\.com\/acme\/new\/pull\/7\n$/);
  assert.equal(
    stderr,
    "acme/rerun\tERROR\n\n1 failed:\n  acme/rerun: writing .github/workflows/offing.yml failed: HTTP 422 – sha wasn't supplied\n",
  );
  assert.ok(requests.every(({ authorization }) => authorization === "Bearer test-token"));

  const writes = requests.filter(({ method }) => method !== "GET");
  assert.deepEqual(
    writes.map(({ method, path }) => `${method} ${path}`),
    [
      "POST /repos/acme/new/git/refs",
      "PUT /repos/acme/new/contents/.github/workflows/offing.yml",
      "POST /repos/acme/new/pulls",
      "PUT /repos/acme/rerun/contents/.github/workflows/offing.yml",
    ],
  );
  assert.deepEqual(writes[0]?.body, { ref: "refs/heads/offing/test", sha: "abc123" });
  assert.deepEqual(writes[1]?.body, {
    message: "chore: add Offing lifecycle scan workflow",
    content: Buffer.from(workflowYaml("v1.0.0", "0 4 * * 1"), "utf8").toString("base64"),
    branch: "offing/test",
  });
  assert.deepEqual(writes[2]?.body, {
    title: PULL_REQUEST_TITLE,
    body: pullRequestBody(),
    head: "offing/test",
    base: "main",
  });
});

test("--apply reports every repository whose branch or pull request could not be created", async () => {
  const { status, stderr } = await rollout(
    ["--repos", "acme/a,acme/b,acme/c", "--action-ref", "v1", "--apply"],
    {
      "GET /repos/acme/a": { body: repository("acme/a") },
      "GET /repos/acme/b": { body: repository("acme/b") },
      "GET /repos/acme/c": { body: repository("acme/c") },
      // acme/a: the default branch cannot be read.
      "GET /repos/acme/a/git/ref/heads/main": { status: 500, body: "not json" },
      // acme/b: the branch cannot be created.
      "GET /repos/acme/b/git/ref/heads/main": { body: { object: { sha: "1" } } },
      "POST /repos/acme/b/git/refs": { status: 403, body: { message: "Resource not accessible" } },
      // acme/c: everything but the pull request works.
      "GET /repos/acme/c/git/ref/heads/main": { body: { object: { sha: "2" } } },
      "POST /repos/acme/c/git/refs": { status: 201, body: {} },
      "PUT /repos/acme/c/contents/.github/workflows/offing.yml": { status: 201, body: {} },
      "POST /repos/acme/c/pulls": { status: 422, body: { message: "A pull request already exists" } },
    },
    "test-token",
  );

  assert.equal(status, 1);
  assert.equal(
    stderr,
    [
      "acme/a\tERROR",
      "acme/b\tERROR",
      "acme/c\tERROR",
      "",
      "3 failed:",
      "  acme/a: reading the default branch failed: HTTP 500",
      "  acme/b: creating offing/lifecycle-scan failed: HTTP 403 – Resource not accessible",
      "  acme/c: opening the pull request failed: HTTP 422 – A pull request already exists",
      "",
    ].join("\n"),
  );
});

test("the run stops with a clear message when GitHub cannot answer the planning calls", async () => {
  const cases: Array<{ args: string[]; routes: Routes; message: string }> = [
    {
      args: ["--org", "acme"],
      routes: { "GET /repos/velella-sh/offing/releases/latest": { status: 503, body: { message: "Unavailable" } } },
      message: "Could not read the latest release: HTTP 503 – Unavailable. Pass --action-ref explicitly.",
    },
    {
      args: ["--org", "acme"],
      routes: { "GET /repos/velella-sh/offing/releases/latest": { body: {} } },
      message: "The latest release has no tag. Pass --action-ref explicitly.",
    },
    {
      args: ["--org", "acme", "--action-ref", "v1"],
      routes: {},
      message: "Listing repositories of acme failed: HTTP 404 – Not Found",
    },
    {
      args: ["--repos", "acme/gone", "--action-ref", "v1"],
      routes: {},
      message: "Fetching acme/gone failed: HTTP 404 – Not Found",
    },
    {
      args: ["--repos", "acme/empty", "--action-ref", "v1"],
      routes: { "GET /repos/acme/empty": { body: repository("acme/empty", { default_branch: "" }) } },
      message: "acme/empty reports no default branch, so a pull request has nowhere to land.",
    },
    {
      args: ["--repos", "not-a-pair", "--action-ref", "v1"],
      routes: {},
      message: 'Expected --repos entries as owner/name, got "not-a-pair".',
    },
    {
      args: ["--repos", "acme/one", "--action-ref", "v1;rm"],
      routes: {},
      message: 'Unsupported action ref "v1;rm".',
    },
  ];
  for (const { args, routes, message } of cases) {
    const result = await rollout(args, routes);
    assert.equal(result.status, 1, args.join(" "));
    assert.equal(result.stdout, "", args.join(" "));
    assert.equal(result.stderr, `${message}\n`, args.join(" "));
  }
});

test("--help prints the usage and exits without calling GitHub", async () => {
  const { status, stdout, requests } = await rollout(["--help"], {});

  assert.equal(status, 0);
  assert.equal(stdout, USAGE);
  assert.deepEqual(requests, []);
});
