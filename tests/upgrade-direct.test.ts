import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";

import { parseCommentCommand, runCommentCommands } from "../src/action-commands.js";
import { command as upgradeCommand } from "../src/commands/upgrade.js";
import type { CommandContext } from "../src/commands/types.js";
import { planUpgrade } from "../src/upgrade/direct.js";
import { publishUpgrade } from "../src/upgrade/publish.js";

const roots: string[] = [];
after(async () => {
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});

test("the upgrade workflow template can reply on an issue", async () => {
  const template = await readFile("templates/workflows/offing-upgrade.yml", "utf8");
  for (const permission of ["contents", "pull-requests", "issues"]) {
    assert.match(template, new RegExp(`^      ${permission}: write\\b`, "m"), permission);
  }
});

async function directory(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-upgrade-test-"));
  roots.push(root);
  return root;
}

function git(root: string, ...args: string[]): string {
  return execFileSync("git", args, { cwd: root, encoding: "utf8" }).trim();
}

/** A sample repository with a bare origin whose default branch is the checkout. */
async function sample(files: Record<string, string>): Promise<{ root: string; origin: string }> {
  const root = await directory();
  const origin = await directory();
  for (const [path, contents] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), contents);
  }
  git(origin, "init", "-q", "--bare");
  git(root, "init", "-q", "-b", "main");
  git(root, "config", "user.name", "Sample");
  git(root, "config", "user.email", "sample@example.invalid");
  git(root, "config", "commit.gpgsign", "false");
  git(root, "config", "core.autocrlf", "false");
  git(root, "add", "-A");
  git(root, "commit", "-qm", "sample");
  git(root, "remote", "add", "origin", origin);
  git(root, "push", "-q", "origin", "main");
  return { root, origin };
}

const nodeFiles = {
  ".nvmrc": "18",
  Dockerfile: "FROM node:18-alpine\n",
  ".github/workflows/ci.yml":
    "jobs:\n  test:\n    steps:\n      - uses: actions/setup-node@v4\n        with:\n          node-version: 18\n",
};

function fakeGitHub(permission: string) {
  const requests: { method: string; path: string; body: string }[] = [];
  const fetchImpl = (input: string | URL | Request, init?: RequestInit): Promise<Response> => {
    const path = new URL(input instanceof Request ? input.url : input).pathname;
    const method = init?.method ?? "GET";
    requests.push({ method, path, body: typeof init?.body === "string" ? init.body : "" });
    if (path.endsWith("/permission")) return Promise.resolve(Response.json({ permission }));
    if (path === "/repos/o/r") return Promise.resolve(Response.json({ default_branch: "main" }));
    if (method === "GET") return Promise.resolve(Response.json([]));
    return Promise.resolve(Response.json({ number: 3, html_url: "https://github.test/o/r/pull/3" }));
  };
  return { requests, fetchImpl };
}

async function withFetch<T>(fetchImpl: typeof fetch, run: () => Promise<T>): Promise<T> {
  const original = globalThis.fetch;
  globalThis.fetch = fetchImpl;
  try {
    return await run();
  } finally {
    globalThis.fetch = original;
  }
}

test("a runtime upgrade changes every pin and keeps each file's newline and image variant", async () => {
  const { root } = await sample(nodeFiles);
  const plan = await planUpgrade(root, "node", "24");
  assert.deepEqual(
    plan.changes.map(({ path, after: text }) => [path, text.trim().split("\n").at(-1)?.trim()]),
    [
      [".github/workflows/ci.yml", "node-version: 24"],
      [".nvmrc", "24"],
      ["Dockerfile", "FROM node:24-alpine"],
    ],
  );
  assert.equal(plan.changes[1]?.after, "24");
  assert.deepEqual(plan.warnings, []);
  assert.equal(await readFile(join(root, ".nvmrc"), "utf8"), "18", "planning writes nothing");
});

test("an end-of-life target is planned with a warning, not refused", async () => {
  const { root } = await sample({ ".nvmrc": "24\n" });
  const plan = await planUpgrade(root, "nodejs", "18");
  assert.equal(plan.changes[0]?.after, "18\n");
  assert.match(plan.warnings.join("\n"), /end-of-life/i);
});

test("an image upgrade rewrites FROM and compose lines and leaves an untagged image to the user", async () => {
  const { root } = await sample({
    Dockerfile: "FROM redis:6-alpine AS cache\nFROM redis\n",
    "compose.yaml": "services:\n  cache:\n    image: redis:6.2\n  other:\n    image: nginx:1.20\n",
  });
  const plan = await planUpgrade(root, "redis", "8");
  assert.deepEqual(
    plan.changes.map(({ after: text }) => text),
    [
      "services:\n  cache:\n    image: redis:8\n  other:\n    image: nginx:1.20\n",
      "FROM redis:8-alpine AS cache\nFROM redis\n",
    ],
  );
  assert.equal(plan.refusals.length, 1);
});

test("an image upgrade moves a codename the target release does not publish, or leaves the line", async () => {
  const { root } = await sample({
    Dockerfile: "FROM python:3.8-slim-bullseye\n",
    "old.Dockerfile": "FROM python:3.8-slim-buster\n",
  });
  const plan = await planUpgrade(root, "image:python", "3.13");
  assert.deepEqual(
    plan.changes.map(({ path, after }) => [path, after]),
    [["Dockerfile", "FROM python:3.13-slim-bookworm\n"]],
  );
  assert.match(plan.warnings.join("\n"), /Dockerfile:1 moves the base image from debian bullseye to bookworm/);
  assert.match(plan.refusals.join("\n"), /old\.Dockerfile:1 was not rewritten: .*"slim-buster"/);
});

test("a package upgrade keeps the range operator and refreshes the lockfile outside the repository", async () => {
  const { root } = await sample({
    "package.json": '{\n  "dependencies": {\n    "express": "^4.17.1"\n  }\n}\n',
    "package-lock.json": "{}\n",
  });
  const plan = await planUpgrade(root, "express", "5.1.0", async (command, args, cwd) => {
    assert.notEqual(cwd, root);
    assert.equal(command, "npm");
    assert.ok(args.includes("--ignore-scripts"));
    await writeFile(join(cwd, "package-lock.json"), '{"lockfileVersion":3}\n');
    return "";
  });
  assert.deepEqual(
    plan.changes.map(({ path }) => path),
    ["package-lock.json", "package.json"],
  );
  assert.match(plan.changes[1]?.after ?? "", /"express": "\^5\.1\.0"/);
});

test("a name that is nothing here, or not a plain name and version, is rejected", async () => {
  const { root } = await sample({ ".nvmrc": "18\n" });
  await assert.rejects(planUpgrade(root, "left-pad", "1.0.0"), /Nothing here/);
  await assert.rejects(planUpgrade(root, "node", "24;rm"), /not a version/);
  await assert.rejects(planUpgrade(root, "../node", "24"), /not a runtime/);
});

test("publishing opens a ready pull request from the sample repository and restores the checkout", async () => {
  const { root, origin } = await sample(nodeFiles);
  const github = fakeGitHub("write");
  const plan = await planUpgrade(root, "node", "24");
  const done = await withFetch(github.fetchImpl, () => publishUpgrade(plan, { root, repository: "o/r", token: "t" }));

  assert.deepEqual([done.status, done.number, done.branch], ["opened", 3, "offing/upgrade/node-24"]);
  assert.equal(git(origin, "show", "offing/upgrade/node-24:Dockerfile"), "FROM node:24-alpine");
  assert.equal(git(root, "rev-parse", "--abbrev-ref", "HEAD"), "main");
  assert.equal(git(root, "status", "--porcelain"), "");
  const created = github.requests.find(({ method, path }) => method === "POST" && path === "/repos/o/r/pulls");
  assert.ok(created && !created.body.includes('"draft"'));
});

async function comment(root: string, permission: string, upgrade = true) {
  const eventPath = join(await directory(), "event.json");
  await writeFile(
    eventPath,
    JSON.stringify({
      issue: { number: 7 },
      comment: { id: 11, body: "/offing upgrade node 24", author_association: "MEMBER", user: { login: "someone" } },
    }),
  );
  const github = fakeGitHub(permission);
  const outcome = await withFetch(github.fetchImpl, () =>
    runCommentCommands({ root, eventPath, repository: "o/r", token: "t", upgrade }),
  );
  return { outcome, requests: github.requests };
}

test("an upgrade comment from a user without write access is rejected and changes nothing", async () => {
  const { root, origin } = await sample(nodeFiles);
  for (const permission of ["read", "triage", "none"]) {
    const { outcome, requests } = await comment(root, permission);
    assert.equal(outcome, "skipped");
    assert.deepEqual(
      requests.map(({ method }) => method),
      ["GET"],
    );
  }
  assert.equal(git(origin, "branch", "--list", "offing/*"), "");
});

test("a workflow that did not opt in ignores an upgrade comment", async () => {
  const { root } = await sample(nodeFiles);
  const { outcome, requests } = await comment(root, "admin", false);
  assert.equal(outcome, "skipped");
  assert.deepEqual(requests, []);
});

test("an upgrade comment from a writer on an issue opens the pull request and replies", async () => {
  const { root, origin } = await sample(nodeFiles);
  const { outcome, requests } = await comment(root, "write");
  assert.equal(outcome, "replied");
  assert.equal(git(origin, "show", "offing/upgrade/node-24:.nvmrc"), "24");
  assert.match(requests.at(-1)?.body ?? "", /pull\/3/);
});

test("the comment parser accepts exactly a name and a version", () => {
  assert.deepEqual(parseCommentCommand("/offing upgrade node 24"), {
    command: { kind: "upgrade", name: "node", version: "24" },
  });
  for (const body of ["/offing upgrade node", "/offing upgrade node 24 --pr", "/offing upgrade $(id) 1"])
    assert.ok("error" in (parseCommentCommand(body) ?? {}), body);
});

/** Runs the CLI command and returns its exit code and the failure it reported. */
async function cli(args: string[]): Promise<{ code: number; failure: string }> {
  let failure = "";
  const context = {
    fail: (_kind: string, message: string) => ((failure = message), 2),
    failError: (error: unknown) => ((failure = String(error)), 2),
  } as Partial<CommandContext> as CommandContext;
  return { code: await upgradeCommand.run(args, context), failure };
}

test("the command previews, writes, and rejects a bad invocation", async () => {
  const { root } = await sample({ ".nvmrc": "18\n" });
  assert.equal((await cli(["node", "24", root, "--dry-run"])).code, 0);
  assert.equal(await readFile(join(root, ".nvmrc"), "utf8"), "18\n");
  assert.equal((await cli(["node", "24", root])).code, 0);
  assert.equal(await readFile(join(root, ".nvmrc"), "utf8"), "24\n");
  assert.equal((await cli(["node", "24", root])).code, 0, "a second run has nothing to change");
  assert.match((await cli(["node"])).failure, /Usage:/);
  assert.match((await cli(["node", "24", root, "--pr", "--dry-run"])).failure, /Usage:/);
  assert.match((await cli(["left-pad", "1.0.0", root])).failure, /Nothing here/);
});

test("the command opens a pull request with --pr, and leaves a branch with other commits alone", async () => {
  const { root, origin } = await sample(nodeFiles);
  // The configured address names the repository; git itself is routed to the local bare origin.
  git(root, "remote", "set-url", "origin", "https://github.com/o/r.git");
  git(root, "config", `url.${origin}.insteadOf`, "https://github.com/o/r.git");
  const github = fakeGitHub("write");
  const token = process.env.GITHUB_TOKEN;
  process.env.GITHUB_TOKEN = "t";
  try {
    await withFetch(github.fetchImpl, async () => {
      assert.deepEqual(await cli(["node", "24", root, "--pr"]), { code: 0, failure: "" });
      assert.equal(git(origin, "show", "offing/upgrade/node-24:.nvmrc"), "24");

      // Someone else pushes to the upgrade branch: the next run must not overwrite it.
      git(root, "fetch", "-q", "origin", "offing/upgrade/node-24");
      git(root, "checkout", "-q", "--detach", "FETCH_HEAD");
      git(root, "commit", "-q", "--allow-empty", "-m", "review fix");
      git(root, "push", "-q", "origin", "HEAD:refs/heads/offing/upgrade/node-24");
      git(root, "checkout", "-q", "main");
      assert.match((await cli(["node", "24", root, "--pr"])).failure, /did not make/);
      assert.equal(git(origin, "log", "-1", "--format=%s", "offing/upgrade/node-24"), "review fix");
    });
  } finally {
    if (token === undefined) delete process.env.GITHUB_TOKEN;
    else process.env.GITHUB_TOKEN = token;
  }
});

test("the command reports a pull request limit and pushes nothing", async () => {
  // A window on every day but today.
  const today = (new Date().getUTCDay() + 6) % 7;
  const days = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"].filter((_, index) => index !== today);
  const config = JSON.stringify({ pullRequests: { window: { days } } });
  const { root, origin } = await sample({ ...nodeFiles, ".offing.json": config });
  git(root, "remote", "set-url", "origin", "https://github.com/o/r.git");
  git(root, "config", `url.${origin}.insteadOf`, "https://github.com/o/r.git");
  const token = process.env.GITHUB_TOKEN;
  process.env.GITHUB_TOKEN = "t";
  try {
    await withFetch(fakeGitHub("write").fetchImpl, async () => {
      assert.deepEqual(await cli(["node", "24", root, "--pr"]), { code: 1, failure: "" });
    });
    assert.equal(git(origin, "branch", "--format=%(refname:short)"), "main");
  } finally {
    if (token === undefined) delete process.env.GITHUB_TOKEN;
    else process.env.GITHUB_TOKEN = token;
  }
});

test("an upgrade comment that cannot be planned replies with the reason", async () => {
  const { root } = await sample({ "README.md": "nothing to upgrade\n" });
  const { outcome, requests } = await comment(root, "write");
  assert.equal(outcome, "replied");
  assert.match(requests.at(-1)?.body ?? "", /Nothing to change/);
});
