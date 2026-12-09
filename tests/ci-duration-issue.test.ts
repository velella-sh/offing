import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

import {
  collectRuns,
  createGitHubIssueClient,
  ISSUE_LABEL,
  ISSUE_MARKER,
  ISSUE_TITLE,
  main,
  parseJobsResponse,
  parseRunsResponse,
  percentile,
  renderSummary,
  summarizeWorkflow,
  type Fetcher,
  type IssueClient,
  type IssueRecord,
} from "../tools/ci-duration.js";

const SCRIPT = resolve(import.meta.dirname, "../tools/ci-duration.js");

/** Two pull request runs that take ten minutes each, so the p50 is over the five-minute target. */
const SLOW_RUNS = JSON.stringify({
  workflow_runs: [
    {
      id: 1,
      event: "pull_request",
      run_started_at: "2026-10-27T10:00:00Z",
      updated_at: "2026-10-27T10:10:00Z",
    },
    {
      id: 2,
      event: "pull_request",
      run_started_at: "2026-10-27T11:00:00Z",
      updated_at: "2026-10-27T11:10:00Z",
    },
  ],
});

const FAST_RUNS = JSON.stringify({
  workflow_runs: [
    {
      id: 3,
      event: "pull_request",
      run_started_at: "2026-10-27T10:00:00Z",
      updated_at: "2026-10-27T10:01:00Z",
    },
  ],
});

const JOBS = JSON.stringify({
  jobs: [
    {
      name: "test",
      status: "completed",
      started_at: "2026-10-27T10:00:00Z",
      completed_at: "2026-10-27T10:08:00Z",
    },
  ],
});

function fetcherFor(runs: string): Fetcher {
  return async (url) => {
    if (url.includes("/actions/workflows/")) return { status: 200, text: runs };
    if (/\/actions\/runs\/\d+\/jobs/.test(url)) return { status: 200, text: JOBS };
    return { status: 404, text: "" };
  };
}

interface Recorded {
  url: string;
  init: RequestInit | undefined;
}

/** A fetch double that records each request and answers from a queue of canned responses. */
function fakeFetch(responses: Response[]): { fetcher: typeof fetch; calls: Recorded[] } {
  const calls: Recorded[] = [];
  const fetcher = (async (input: string | URL | Request, init?: RequestInit) => {
    calls.push({ url: String(input), init });
    const next = responses.shift();
    if (!next) throw new Error("unexpected request");
    return next;
  }) as typeof fetch;
  return { fetcher, calls };
}

function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

async function captureStdout(run: () => Promise<unknown>): Promise<string> {
  const original = process.stdout.write.bind(process.stdout);
  let out = "";
  process.stdout.write = ((chunk: string | Uint8Array) => {
    out += typeof chunk === "string" ? chunk : Buffer.from(chunk).toString("utf8");
    return true;
  }) as typeof process.stdout.write;
  try {
    await run();
  } finally {
    process.stdout.write = original;
  }
  return out;
}

async function withTempDir(run: (dir: string) => Promise<void>): Promise<void> {
  const dir = await mkdtemp(join(tmpdir(), "offing-ci-duration-issue-"));
  try {
    await run(dir);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

test("percentile rejects a rank outside 0 to 100", () => {
  assert.throws(() => percentile([1, 2], 101), /between 0 and 100/);
  assert.throws(() => percentile([1, 2], Number.NaN), /between 0 and 100/);
});

test("the response parsers refuse a body without the expected array", () => {
  assert.throws(() => parseRunsResponse("{}"), /no workflow_runs array/);
  assert.throws(() => parseJobsResponse(JSON.stringify({ jobs: {} })), /no jobs array/);
});

test("a summary with no runs says no pull request runs were included", () => {
  const report = summarizeWorkflow({ date: "2026-10-28", workflow: "ci.yml", runs: [], jobsByRun: new Map() });
  const summary = renderSummary(report);
  assert.match(summary, /Measured the last 0 completed runs of `ci\.yml`/);
  assert.match(summary, /\| — \| 0 \| — \| — \|/);
  assert.match(summary, /No completed pull request runs were included\./);
});

test("collectRuns fails with the jobs URL when a jobs request errors", async () => {
  const fetcher: Fetcher = async (url) =>
    url.includes("/actions/workflows/") ? { status: 200, text: SLOW_RUNS } : { status: 403, text: "" };
  await assert.rejects(
    () => collectRuns({ repo: "x/y", workflow: "ci.yml", fetcher, limit: 1 }),
    /HTTP 403 for https:\/\/api\.github\.com\/repos\/x\/y\/actions\/runs\/1\/jobs/,
  );
});

test("collectRuns uses the global fetch by default and sends no token when none is given", async () => {
  const original = globalThis.fetch;
  const seen: Array<{ url: string; headers: Record<string, string> }> = [];
  globalThis.fetch = (async (input: string | URL | Request, init?: RequestInit) => {
    seen.push({ url: String(input), headers: (init?.headers ?? {}) as Record<string, string> });
    const url = String(input);
    return new Response(url.includes("/actions/workflows/") ? FAST_RUNS : JOBS, { status: 200 });
  }) as typeof fetch;
  try {
    await withTempDir(async (dir) => {
      const outPath = join(dir, "out.json");
      const savedToken = { github: process.env.GITHUB_TOKEN, gh: process.env.GH_TOKEN };
      delete process.env.GITHUB_TOKEN;
      delete process.env.GH_TOKEN;
      try {
        const out = await captureStdout(() => main(["--repo", "a/b", "--date", "2026-10-28", "--out", outPath]));
        assert.match(out, /### CI duration/);
        assert.match(out, /within the five-minute target: 1m 0s/);
      } finally {
        if (savedToken.github !== undefined) process.env.GITHUB_TOKEN = savedToken.github;
        if (savedToken.gh !== undefined) process.env.GH_TOKEN = savedToken.gh;
      }
      const saved = JSON.parse(await readFile(outPath, "utf8")) as { runs: number; slowPullRequests: boolean };
      assert.equal(saved.runs, 1);
      assert.equal(saved.slowPullRequests, false);
    });
  } finally {
    globalThis.fetch = original;
  }
  assert.equal(seen.length, 2);
  assert.match(seen[0]!.url, /repos\/a\/b\/actions\/workflows\/ci\.yml\/runs/);
  assert.equal(seen[0]!.headers.Authorization, undefined);
  assert.equal(seen[0]!.headers["User-Agent"]?.startsWith("offing-ci-duration"), true);
});

test("the GitHub issue client lists open issues without pull requests", async () => {
  const { fetcher, calls } = fakeFetch([
    json([
      { number: 1, title: "issue", state: "open" },
      { number: 2, title: "pr", state: "open", pull_request: {} },
    ]),
  ]);
  const client = createGitHubIssueClient("secret", fetcher);
  const issues = await client.listOpenIssues("velella-sh/offing");
  assert.deepEqual(
    issues.map((issue) => issue.number),
    [1],
  );
  assert.equal(calls[0]?.url, "https://api.github.com/repos/velella-sh/offing/issues?state=open&per_page=100");
  const headers = calls[0]?.init?.headers as Record<string, string>;
  assert.equal(headers.Authorization, "Bearer secret");
});

test("the GitHub issue client creates and updates issues with JSON bodies", async () => {
  const { fetcher, calls } = fakeFetch([
    json({ number: 5, title: ISSUE_TITLE, state: "open" }, 201),
    json({ number: 5, title: ISSUE_TITLE, state: "open", body: "new" }),
  ]);
  const client = createGitHubIssueClient("secret", fetcher);
  const created = await client.createIssue("o/r", ISSUE_TITLE, "body", [ISSUE_LABEL]);
  assert.equal(created.number, 5);
  assert.equal(calls[0]?.url, "https://api.github.com/repos/o/r/issues");
  assert.equal(calls[0]?.init?.method, "POST");
  assert.deepEqual(JSON.parse(String(calls[0]?.init?.body)), {
    title: ISSUE_TITLE,
    body: "body",
    labels: [ISSUE_LABEL],
  });

  const updated = await client.updateIssue("o/r", 5, "new");
  assert.equal(updated.body, "new");
  assert.equal(calls[1]?.url, "https://api.github.com/repos/o/r/issues/5");
  assert.equal(calls[1]?.init?.method, "PATCH");
  assert.deepEqual(JSON.parse(String(calls[1]?.init?.body)), { body: "new" });
});

test("the GitHub issue client reports HTTP failures with the status and body", async () => {
  const failing = createGitHubIssueClient(
    "t",
    fakeFetch([
      new Response("nope", { status: 401 }),
      new Response("bad labels", { status: 422 }),
      new Response("gone", { status: 404 }),
    ]).fetcher,
  );
  await assert.rejects(() => failing.listOpenIssues("o/r"), /Failed to list issues: HTTP 401/);
  await assert.rejects(() => failing.createIssue("o/r", "t", "b", []), /Failed to create issue: HTTP 422 bad labels/);
  await assert.rejects(() => failing.updateIssue("o/r", 9, "b"), /Failed to update issue #9: HTTP 404 gone/);
});

test("main with --open-issue needs a token or an injected client", async () => {
  await withTempDir(async (dir) => {
    const savedToken = { github: process.env.GITHUB_TOKEN, gh: process.env.GH_TOKEN };
    delete process.env.GITHUB_TOKEN;
    delete process.env.GH_TOKEN;
    try {
      await assert.rejects(
        () =>
          main(["--date", "2026-10-28", "--summary", join(dir, "s.md"), "--out", join(dir, "o.json"), "--open-issue"], {
            fetcher: fetcherFor(SLOW_RUNS),
          }),
        /--open-issue needs GITHUB_TOKEN, GH_TOKEN, or --token/,
      );
    } finally {
      if (savedToken.github !== undefined) process.env.GITHUB_TOKEN = savedToken.github;
      if (savedToken.gh !== undefined) process.env.GH_TOKEN = savedToken.gh;
    }
  });
});

test("main with --open-issue opens, updates, or skips the slow-CI issue", async () => {
  await withTempDir(async (dir) => {
    const base = [
      "--repo",
      "o/r",
      "--date",
      "2026-10-28",
      "--summary",
      join(dir, "s.md"),
      "--out",
      join(dir, "o.json"),
    ];
    const created: string[] = [];
    const updated: number[] = [];
    const client = (existing: IssueRecord[]): IssueClient => ({
      async listOpenIssues() {
        return existing;
      },
      async createIssue(_repo, title, body, labels) {
        created.push(`${title}|${labels.join(",")}`);
        assert.ok(body.startsWith(ISSUE_MARKER));
        return { number: 41, title, state: "open", html_url: "https://example.test/41" };
      },
      async updateIssue(_repo, number) {
        updated.push(number);
        return { number, title: ISSUE_TITLE, state: "open" };
      },
    });

    const opened = await captureStdout(() =>
      main([...base, "--open-issue"], { fetcher: fetcherFor(SLOW_RUNS), issueClient: client([]) }),
    );
    assert.match(opened, /Opened issue #41: https:\/\/example\.test\/41/);
    assert.deepEqual(created, [`${ISSUE_TITLE}|${ISSUE_LABEL}`]);

    const existing = [{ number: 7, title: ISSUE_TITLE, state: "open" }];
    const refreshed = await captureStdout(() =>
      main([...base, "--open-issue"], { fetcher: fetcherFor(SLOW_RUNS), issueClient: client(existing) }),
    );
    assert.match(refreshed, /Updated issue #7: \n/);
    assert.deepEqual(updated, [7]);

    const skipped = await captureStdout(() =>
      main([...base, "--open-issue"], { fetcher: fetcherFor(FAST_RUNS), issueClient: client(existing) }),
    );
    assert.match(skipped, /within the target; no issue opened/);
    assert.deepEqual(updated, [7]);
    assert.equal(created.length, 1);
  });
});

test("the command line reports an argument error on stderr and exits 1", () => {
  const result = spawnSync(process.execPath, [SCRIPT, "--bogus"], { encoding: "utf8" });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /Unexpected argument "--bogus"/);
});
