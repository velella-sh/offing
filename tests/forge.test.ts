import assert from "node:assert/strict";
import test from "node:test";

import { detectForge, keepTokenOnForge, postForgeStatus } from "../src/forge.js";

const forgejo = {
  FORGEJO_ACTIONS: "true",
  GITEA_ACTIONS: "true",
  GITHUB_SERVER_URL: "https://codeberg.org",
  GITHUB_API_URL: "https://codeberg.org/api/v1",
  "INPUT_GITHUB-TOKEN": "secret",
};

test("Forgejo and Gitea are detected from the runner variables", () => {
  assert.equal(detectForge(forgejo), "forgejo");
  assert.equal(detectForge({ GITEA_ACTIONS: "true" }), "gitea");
  assert.equal(detectForge({ GITHUB_ACTIONS: "true" }), undefined);
});

test("the token is kept only when the API is on the detected server", () => {
  const kept: Record<string, string | undefined> = { ...forgejo };
  assert.equal(keepTokenOnForge(kept), true);
  assert.equal(kept["INPUT_GITHUB-TOKEN"], "secret");
  for (const api of [undefined, "https://api.github.com", "http://codeberg.org/api/v1", "not a url"]) {
    const env: Record<string, string | undefined> = { ...forgejo, GITHUB_API_URL: api };
    assert.equal(keepTokenOnForge(env), false, String(api));
    assert.equal(env["INPUT_GITHUB-TOKEN"], undefined, String(api));
  }
  const github = { GITHUB_API_URL: "https://api.github.com", "INPUT_GITHUB-TOKEN": "secret" };
  assert.equal(keepTokenOnForge(github), true);
  assert.equal(github["INPUT_GITHUB-TOKEN"], "secret");
});

test("the commit status is posted to the server's statuses endpoint", async (context) => {
  const fetched = context.mock.method(globalThis, "fetch", async () => new Response("{}", { status: 201 }));
  await postForgeStatus({ ...forgejo, GITHUB_REPOSITORY: "owner/repo" }, "abc123", 1, true);
  const [url, init] = fetched.mock.calls[0]!.arguments as [string, RequestInit];
  assert.equal(url, "https://codeberg.org/api/v1/repos/owner/repo/statuses/abc123");
  assert.equal(init.method, "POST");
  assert.equal(init.redirect, "error");
  assert.deepEqual(JSON.parse(String(init.body)), {
    context: "offing",
    state: "failure",
    description: "1 lifecycle finding, gate failed",
  });
});

test("a fork pull request gets a notice instead of a commit status", async (context) => {
  const fetched = context.mock.method(globalThis, "fetch", async () => new Response("{}", { status: 201 }));
  const logged = context.mock.method(console, "log", () => {});
  await postForgeStatus({ ...forgejo, GITHUB_REPOSITORY: "owner/repo" }, "abc123", 1, false, true);
  assert.equal(fetched.mock.callCount(), 0);
  assert.match(String(logged.mock.calls[0]?.arguments[0]), /commit status skipped/);
});
