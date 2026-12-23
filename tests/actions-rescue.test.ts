import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { after, test } from "node:test";

import { describeRescue, originRepository, rescueCheckout, rescueOrganization } from "../src/actions-rescue.js";

const roots: string[] = [];
const realFetch = globalThis.fetch;

after(async () => {
  globalThis.fetch = realFetch;
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});

const git = (root: string, ...args: string[]): string =>
  execFileSync("git", ["-C", root, ...args], { encoding: "utf8" }).trim();

/** Every pattern of the rescue: old actions, set-output, save-state, artifact v3, job and service images. */
const WORKFLOW = `on: push
jobs:
  test:
    runs-on: ubuntu-latest
    container: node:18
    services:
      db:
        image: postgres:12
    steps:
      - uses: actions/checkout@v3
      - uses: actions/upload-artifact@v3
      - run: echo "::set-output name=a::b"
      - run: echo "::save-state name=c::d"
`;

/** `<server>/o/r.git` is a bare origin; the returned checkout is a clone of it with one workflow. */
async function repository(): Promise<{ server: string; remote: string; root: string }> {
  const directory = await mkdtemp(join(tmpdir(), "offing-rescue-test-"));
  roots.push(directory);
  const server = pathToFileURL(directory).href;
  const remote = join(directory, "o", "r.git");
  const root = join(directory, "work");
  await mkdir(remote, { recursive: true });
  execFileSync("git", ["init", "--bare", "-q", "-b", "main", remote]);
  execFileSync("git", ["clone", "-q", `${server}/o/r.git`, root], { stdio: "ignore" });
  git(root, "config", "core.autocrlf", "false");
  await mkdir(join(root, ".github", "workflows"), { recursive: true });
  await writeFile(join(root, ".github", "workflows", "ci.yml"), WORKFLOW);
  git(root, "add", ".");
  git(root, "-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-q", "-m", "init");
  git(root, "push", "-q", "origin", "HEAD:main");
  return { server, remote, root };
}

function stubGitHub(): void {
  globalThis.fetch = (async (input: string | URL | Request, init?: RequestInit) => {
    const url = new URL(String(input));
    if (url.pathname === "/repos/o/r") return Response.json({ default_branch: "main" });
    if (url.pathname === "/orgs/o/repos") {
      return Response.json([
        { full_name: "o/r", default_branch: "main" },
        { full_name: "o/missing", default_branch: "main" },
        { full_name: "o/old", default_branch: "main", archived: true },
      ]);
    }
    if (url.pathname === "/repos/o/missing") return new Response("{}", { status: 404 });
    if (init?.method === "POST") return Response.json({ number: 1, html_url: "https://github.com/o/r/pull/1" });
    return Response.json([]);
  }) as typeof fetch;
}

const fixed = async (remote: string): Promise<void> => {
  const workflow = git(remote, "show", "offing/actions-rescue:.github/workflows/ci.yml");
  assert.match(workflow, /container: node:22\n/);
  assert.match(workflow, /actions\/checkout@v5/);
  assert.match(workflow, /actions\/upload-artifact@v6/);
  assert.match(workflow, /GITHUB_OUTPUT/);
  assert.match(workflow, /GITHUB_STATE/);
  // A database major needs a data migration, so it is reported and left alone.
  assert.match(workflow, /image: postgres:12/);
};

test("one pull request fixes every pattern and restores the checkout", async () => {
  const { server, remote, root } = await repository();
  stubGitHub();
  const outcome = await rescueCheckout(root, "o/r", { token: "t", origin: server });
  assert.equal(outcome.status, "opened");
  assert.match(describeRescue(outcome), /warning: \.github\/workflows\/ci\.yml:8: /);
  await fixed(remote);
  assert.equal(git(root, "rev-parse", "--abbrev-ref", "HEAD"), "main");
  assert.equal(await readFile(join(root, ".github", "workflows", "ci.yml"), "utf8"), WORKFLOW);
});

test("a checkout with commits that origin does not have is refused", async () => {
  const { server, root } = await repository();
  stubGitHub();
  git(root, "-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-q", "--allow-empty", "-m", "local");
  await assert.rejects(rescueCheckout(root, "o/r", { token: "t", origin: server }), /latest main from origin/);
});

test("an organization run opens one pull request per repository and reports failures", async () => {
  const { server, remote } = await repository();
  stubGitHub();
  const { results, failures } = await rescueOrganization("o", { token: "t", origin: server });
  assert.deepEqual(
    results.map(({ repository, status }) => [repository, status]),
    [["o/r", "opened"]],
  );
  assert.deepEqual(
    failures.map(({ repository }) => repository),
    ["o/missing"],
  );
  assert.equal(process.env.GIT_CONFIG_VALUE_0, undefined);
  await fixed(remote);
});

test("only origins on the expected server name a repository", () => {
  assert.equal(originRepository("git@github.com:o/r.git"), "o/r");
  assert.equal(originRepository("https://github.com/o/r"), "o/r");
  assert.equal(originRepository("https://github.com.evil.example/o/r"), undefined);
});
