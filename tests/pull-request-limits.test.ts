import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";

import { publishGroupedFixes, reconcileAutopilotPullRequest } from "../src/action-fix-pr.js";
import { validateConfig } from "../src/config.js";
import { builtInDetectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import { openingRefusal, weekDays, windowRefusal } from "../src/pull-request-limits.js";
import { publishUpgrade } from "../src/upgrade/publish.js";

const roots: string[] = [];

after(async () => {
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});

async function scratch(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-limits-"));
  roots.push(root);
  return root;
}

function git(root: string, ...args: string[]): string {
  return execFileSync("git", ["-C", root, ...args], { encoding: "utf8" }).trim();
}

/** A committed sample repository with a fix in two ecosystems, and a bare `origin` so every push stays local. */
async function sample(pullRequests: unknown) {
  const root = await scratch();
  const files = {
    ".offing.json": JSON.stringify({ pullRequests }),
    ".github/workflows/ci.yml": "jobs:\n  test:\n    steps:\n      - uses: actions/checkout@v4\n",
    Dockerfile: "FROM node:18-alpine\n",
  };
  for (const [path, text] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), text);
  }
  git(root, "init", "-q", "-b", "main");
  for (const [key, value] of [
    ["user.email", "offing@example.com"],
    ["user.name", "Offing test"],
    ["core.autocrlf", "false"],
  ] as const)
    git(root, "config", key, value);
  git(root, "add", ".");
  git(root, "commit", "-q", "-m", "init");
  const remote = join(await scratch(), "remote.git");
  execFileSync("git", ["init", "--bare", "-q", remote]);
  git(root, "remote", "add", "origin", remote);
  git(root, "push", "-q", "origin", "main");
  const branches = () => git(remote, "for-each-ref", "--format=%(refname:short)", "refs/heads").split("\n");
  return { root, branches };
}

interface Pull {
  number: number;
  state: string;
  head: { ref: string; repo: { full_name: string } };
}

const pull = (number: number, ref: string): Pull => ({
  number,
  state: "open",
  head: { ref, repo: { full_name: "o/r" } },
});

/** Runs `action` against an in-memory pulls API and returns what it opened and closed. */
async function onGitHub<T>(pulls: Pull[], action: () => Promise<T>) {
  const opened: string[] = [];
  const realFetch = globalThis.fetch;
  globalThis.fetch = (async (input: string | URL | Request, init?: RequestInit) => {
    const url = new URL(String(input));
    const body = JSON.parse(String(init?.body ?? "{}")) as { head?: string; state?: string };
    if (init?.method === "POST" && url.pathname.endsWith("/pulls")) {
      opened.push(body.head ?? "");
      pulls.push(pull(pulls.length + 1, body.head ?? ""));
      return Response.json(pulls.at(-1));
    }
    if (init?.method === "PATCH") {
      const found = pulls.find(({ number }) => url.pathname.endsWith(`/${number}`));
      if (found && body.state) found.state = body.state;
      return Response.json({});
    }
    if (url.pathname.endsWith("/repos/o/r")) return Response.json({ default_branch: "main" });
    const head = url.searchParams.get("head")?.slice("o:".length);
    const state = url.searchParams.get("state");
    return Response.json(
      pulls.filter((item) => (!head || item.head.ref === head) && (state === "all" || item.state === state)),
    );
  }) as typeof fetch;
  try {
    return { result: await action(), opened, open: pulls.filter(({ state }) => state === "open") };
  } finally {
    globalThis.fetch = realFetch;
  }
}

const target = (root: string) => ({ root, repository: "o/r", token: "t", baseBranch: "main" });

const fixes = async (root: string) => publishGroupedFixes(await scanRepository(root, builtInDetectors), target(root));

/** A window on every day but today. */
const closedToday = { days: weekDays.filter((_, index) => index !== (new Date().getUTCDay() + 6) % 7) };

const upgrade = { name: "nodejs", version: "24", refusals: [], warnings: [] };

for (const [limit, limits, open] of [
  ["outside the window", { window: closedToday }, []],
  ["at the cap", { maxOpen: 1 }, [pull(1, "offing/other")]],
] as const) {
  test(`fix-pr, Autopilot and upgrade push and open nothing ${limit}`, async () => {
    const { root, branches } = await sample(limits);
    const head = git(root, "rev-parse", "HEAD");
    const { result, opened } = await onGitHub([...open], async () => [
      ...(await fixes(root)),
      await reconcileAutopilotPullRequest(
        { ...target(root), apiUrl: "https://api.github.com", base: head, wave: 0 },
        { head, draft: false, body: "" },
      ),
      await publishUpgrade(
        { ...upgrade, changes: [{ path: "Dockerfile", before: "", after: "FROM node:24-alpine\n" }] },
        target(root),
      ),
    ]);
    assert.deepEqual(
      result.map(({ status }) => status),
      ["deferred", "deferred", "deferred"],
    );
    assert.deepEqual(opened, []);
    assert.deepEqual(branches(), ["main"]);
  });
}

test("grouping by ecosystem replaces the combined pull request with one each, up to the cap", async () => {
  const { root, branches } = await sample({ groupBy: "ecosystem" });
  const head = git(root, "rev-parse", "HEAD");
  git(root, "push", "-q", "origin", "main:offing/fixes");
  const split = await onGitHub([pull(1, "offing/fixes")], () => fixes(root));
  assert.equal(split.opened.length, 2);
  assert.ok(split.opened.every((branch) => branch.startsWith("offing/fixes-")));
  assert.deepEqual(
    split.open.map(({ head: { ref } }) => ref),
    split.opened,
  );
  assert.equal(git(root, "rev-parse", "HEAD"), head);
  for (const branch of split.opened) assert.equal(git(root, "rev-list", "--count", `main..${branch}`), "1");
  assert.ok(split.opened.every((branch) => branches().includes(branch)));

  const capped = await sample({ groupBy: "ecosystem", maxOpen: 1 });
  const one = await onGitHub([], () => fixes(capped.root));
  assert.equal(one.opened.length, 1);
  assert.deepEqual(
    one.result.map(({ status }) => status),
    ["opened", "deferred"],
  );
});

test("an open pull request is refreshed outside the window", async () => {
  const { root } = await sample({ window: closedToday });
  const done = await onGitHub([pull(1, "offing/fixes")], () => fixes(root));
  assert.equal(done.result[0]?.status, "updated");
});

test("the window follows its time zone, and forks do not fill the cap", async () => {
  const window = { days: ["mon" as const], start: "09:00", end: "17:00", timezone: "Europe/Berlin" };
  // Monday 2026-12-21, 09:00 and 17:00 in Berlin.
  assert.equal(windowRefusal(window, new Date("2026-12-21T08:00:00Z")), undefined);
  assert.match(windowRefusal(window, new Date("2026-12-21T16:00:00Z")) ?? "", /outside pullRequests\.window/);
  const fork = { number: 2, head: { ref: "offing/fixes", repo: { full_name: "fork/r" } } };
  assert.equal(await openingRefusal({ maxOpen: 1 }, "o/r", () => Promise.resolve([fork])), undefined);
});

test("invalid pull request limits are rejected", () => {
  for (const pullRequests of [
    [],
    { max: 1 },
    { maxOpen: 0 },
    { groupBy: "file" },
    { window: { days: [] } },
    { window: { start: "9:00" } },
    { window: { start: "17:00", end: "09:00" } },
    { window: { timezone: "Mars/Base" } },
  ])
    assert.throws(() => validateConfig({ pullRequests }), /Invalid/, JSON.stringify(pullRequests));
});
