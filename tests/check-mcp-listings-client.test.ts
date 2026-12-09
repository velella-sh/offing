import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

import {
  ISSUE_MARKER,
  ISSUE_TITLE,
  LISTINGS,
  checkListing,
  createGitHubIssueClient,
  defaultFetchText,
  main,
  type IssueClient,
  type IssueRecord,
  type Listing,
  type TextFetcher,
} from "../tools/check-mcp-listings.js";

const EXPECTED = "0.7.1";
const SCRIPT = resolve(import.meta.dirname, "../tools/check-mcp-listings.js");
const SERVER_JSON = JSON.stringify({ version: EXPECTED, packages: [{ version: EXPECTED }] });

const listing = (check: Listing["check"]): Listing => ({
  id: `x-${check}`,
  name: `X ${check}`,
  url: `https://example.com/${check}`,
  update: "test",
  account: "test",
  check,
  checkUrl: `https://example.com/check/${check}`,
});

const respond =
  (status: number | null, text = "", error?: string): TextFetcher =>
  async () => ({ status, text, ...(error === undefined ? {} : { error }) });

/** Answers every checked listing with the expected version, or a stale one for the official Registry. */
function catalogFetcher(registryVersion: string): TextFetcher {
  return async (url) => {
    const { hostname } = new URL(url);
    if (hostname === "registry.modelcontextprotocol.io") {
      return { status: 200, text: JSON.stringify({ server: { version: registryVersion } }) };
    }
    if (hostname === "raw.githubusercontent.com") return { status: 200, text: `version: ${EXPECTED}\n` };
    return { status: 200, text: `<p>offing ${EXPECTED}</p>` };
  };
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

async function silenceStderr<T>(run: () => Promise<T>): Promise<{ value: T; err: string }> {
  const original = process.stderr.write.bind(process.stderr);
  let err = "";
  process.stderr.write = ((chunk: string | Uint8Array) => {
    err += typeof chunk === "string" ? chunk : Buffer.from(chunk).toString("utf8");
    return true;
  }) as typeof process.stderr.write;
  try {
    return { value: await run(), err };
  } finally {
    process.stderr.write = original;
  }
}

function fakeFetch(responses: Response[]): {
  fetcher: typeof fetch;
  calls: Array<{ url: string; init?: RequestInit }>;
} {
  const calls: Array<{ url: string; init?: RequestInit }> = [];
  const fetcher = (async (input: string | URL | Request, init?: RequestInit) => {
    calls.push({ url: String(input), ...(init === undefined ? {} : { init }) });
    const next = responses.shift();
    if (!next) throw new Error("unexpected request");
    return next;
  }) as typeof fetch;
  return { fetcher, calls };
}

test("an unreachable fetch without an error message reads as fetch failed", async () => {
  const result = await checkListing(listing("html-semver"), EXPECTED, respond(null));
  assert.equal(result.status, "unreachable");
  assert.equal(result.detail, "fetch failed");
});

test("an http-ok listing maps 404 to not listed, other errors to unreachable, and success to current", async () => {
  const missing = await checkListing(listing("http-ok"), EXPECTED, respond(404));
  assert.equal(missing.status, "not-listed");
  assert.equal(missing.detail, "HTTP 404");

  const broken = await checkListing(listing("http-ok"), EXPECTED, respond(503));
  assert.equal(broken.status, "unreachable");
  assert.equal(broken.detail, "HTTP 503");

  const present = await checkListing(listing("http-ok"), EXPECTED, respond(200, "<html></html>"));
  assert.equal(present.status, "current");
  assert.equal(present.observedVersion, EXPECTED);
  assert.match(present.detail ?? "", /HTTP 200; listing present/);
});

test("a version listing maps 404 and 5xx, and reports a missing version as not listed", async () => {
  assert.equal((await checkListing(listing("docker-server-yaml"), EXPECTED, respond(404))).status, "not-listed");
  const broken = await checkListing(listing("official-registry-latest"), EXPECTED, respond(500));
  assert.equal(broken.status, "unreachable");
  assert.equal(broken.detail, "HTTP 500");

  const blank = await checkListing(listing("docker-server-yaml"), EXPECTED, respond(200, "name: offing\n"));
  assert.equal(blank.status, "not-listed");
  assert.equal(blank.detail, "No version found in the listing response");

  const current = await checkListing(listing("docker-server-yaml"), EXPECTED, respond(200, `version: ${EXPECTED}\n`));
  assert.equal(current.status, "current");
  assert.equal(current.observedVersion, EXPECTED);
});

test("defaultFetchText returns the status and body, and turns a thrown fetch into an error", async () => {
  const original = globalThis.fetch;
  const seen: Array<{ url: string; init?: RequestInit }> = [];
  try {
    globalThis.fetch = (async (input: string | URL | Request, init?: RequestInit) => {
      seen.push({ url: String(input), ...(init === undefined ? {} : { init }) });
      return new Response("hello", { status: 202 });
    }) as typeof fetch;
    assert.deepEqual(await defaultFetchText("https://example.com/a", 50), { status: 202, text: "hello" });
    const headers = seen[0]?.init?.headers as Record<string, string>;
    assert.match(headers["user-agent"] ?? "", /^offing mcp-listings-check/);
    assert.equal(seen[0]?.init?.redirect, "follow");

    globalThis.fetch = (async () => {
      throw new Error(`boom ${"x".repeat(300)}`);
    }) as typeof fetch;
    const failed = await defaultFetchText("https://example.com/b");
    assert.equal(failed.status, null);
    assert.equal(failed.text, "");
    assert.equal(failed.error?.length, 160);
    assert.ok(failed.error?.startsWith("boom "));
  } finally {
    globalThis.fetch = original;
  }
});

test("the GitHub issue client lists, creates, and updates issues", async () => {
  const { fetcher, calls } = fakeFetch([
    new Response(
      JSON.stringify([
        { number: 1, title: "a", state: "open" },
        { number: 2, title: "pr", state: "open", pull_request: {} },
      ]),
    ),
    new Response(JSON.stringify({ number: 3, title: ISSUE_TITLE, state: "open" }), { status: 201 }),
    new Response(JSON.stringify({ number: 3, title: ISSUE_TITLE, state: "open", body: "b2" })),
  ]);
  const client = createGitHubIssueClient("tok", fetcher);
  assert.deepEqual(
    (await client.listOpenIssues("o/r")).map((issue) => issue.number),
    [1],
  );
  assert.equal((await client.createIssue("o/r", ISSUE_TITLE, "b1")).number, 3);
  assert.equal((await client.updateIssue("o/r", 3, "b2")).body, "b2");

  assert.equal(calls[0]?.url, "https://api.github.com/repos/o/r/issues?state=open&per_page=100");
  assert.equal((calls[0]?.init?.headers as Record<string, string>).Authorization, "Bearer tok");
  assert.equal(calls[1]?.init?.method, "POST");
  assert.deepEqual(JSON.parse(String(calls[1]?.init?.body)), {
    title: ISSUE_TITLE,
    body: "b1",
    labels: ["area: agent", "area: release"],
  });
  assert.equal(calls[2]?.url, "https://api.github.com/repos/o/r/issues/3");
  assert.equal(calls[2]?.init?.method, "PATCH");
});

test("the GitHub issue client reports HTTP failures", async () => {
  const client = createGitHubIssueClient(
    "tok",
    fakeFetch([
      new Response("", { status: 500 }),
      new Response("denied", { status: 403 }),
      new Response("missing", { status: 404 }),
    ]).fetcher,
  );
  await assert.rejects(() => client.listOpenIssues("o/r"), /Failed to list issues: HTTP 500/);
  await assert.rejects(() => client.createIssue("o/r", "t", "b"), /Failed to create issue: HTTP 403 denied/);
  await assert.rejects(() => client.updateIssue("o/r", 4, "b"), /Failed to update issue #4: HTTP 404 missing/);
});

test("main with --open-issue needs a token or an injected client", async () => {
  const saved = { github: process.env.GITHUB_TOKEN, gh: process.env.GH_TOKEN };
  delete process.env.GITHUB_TOKEN;
  delete process.env.GH_TOKEN;
  try {
    await captureStdout(() =>
      assert.rejects(
        () =>
          main(["--open-issue"], {
            readFile: async () => SERVER_JSON,
            fetchText: catalogFetcher(EXPECTED),
          }),
        /--open-issue needs GITHUB_TOKEN, GH_TOKEN, or --token/,
      ),
    );
  } finally {
    if (saved.github !== undefined) process.env.GITHUB_TOKEN = saved.github;
    if (saved.gh !== undefined) process.env.GH_TOKEN = saved.gh;
  }
});

test("main with --open-issue opens, updates, or skips the stale-listing issue", async () => {
  const dir = await mkdtemp(join(tmpdir(), "offing-mcp-listings-client-"));
  try {
    const summary = join(dir, "summary.md");
    const created: string[] = [];
    const updated: number[] = [];
    const client = (existing: IssueRecord[]): IssueClient => ({
      async listOpenIssues() {
        return existing;
      },
      async createIssue(_repo, title, body) {
        created.push(title);
        assert.ok(body.startsWith(ISSUE_MARKER));
        return { number: 30, title, state: "open", html_url: "https://example.test/30" };
      },
      async updateIssue(_repo, number) {
        updated.push(number);
        return { number, title: ISSUE_TITLE, state: "open", html_url: "https://example.test/8" };
      },
    });
    const args = ["--summary", summary, "--open-issue", "--repo", "o/r"];

    const opened = await silenceStderr(() =>
      captureStdout(() =>
        main(args, { readFile: async () => SERVER_JSON, fetchText: catalogFetcher("0.6.0"), issueClient: client([]) }),
      ),
    );
    assert.match(opened.value, /Opened issue #30: https:\/\/example\.test\/30/);
    assert.match(opened.err, /Stale MCP listings: official-mcp-registry/);
    assert.deepEqual(created, [ISSUE_TITLE]);

    const existing = [{ number: 8, title: "x", body: ISSUE_MARKER, state: "open" }];
    const refreshed = await silenceStderr(() =>
      captureStdout(() =>
        main(args, {
          readFile: async () => SERVER_JSON,
          fetchText: catalogFetcher("0.6.0"),
          issueClient: client(existing),
        }),
      ),
    );
    assert.match(refreshed.value, /Updated issue #8: https:\/\/example\.test\/8/);
    assert.deepEqual(updated, [8]);

    let code = -1;
    const clean = await captureStdout(async () => {
      code = await main(args, {
        readFile: async () => SERVER_JSON,
        fetchText: catalogFetcher(EXPECTED),
        issueClient: client(existing),
      });
    });
    assert.equal(code, 0);
    assert.match(clean, /No stale listings; no issue opened\./);
    assert.deepEqual(updated, [8]);

    const written = await readFile(summary, "utf8");
    assert.equal(written.match(/### MCP directory listings/g)?.length, 3);
    assert.match(written, new RegExp(`Current:\\*\\* ${LISTINGS.filter((l) => l.check !== "skip").length}`));
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});

test("the command line exits 2 with the error when server.json cannot be read", () => {
  const result = spawnSync(process.execPath, [SCRIPT, "--server", join(tmpdir(), "offing-missing-server.json")], {
    encoding: "utf8",
  });
  assert.equal(result.status, 2);
  assert.match(result.stderr, /ENOENT/);
});
