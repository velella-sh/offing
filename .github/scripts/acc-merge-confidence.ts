/**
 * Acceptance for merge confidence: installs a packed Offing, runs its fix pull request against a local Git remote and
 * a stubbed GitHub API, and checks every number in the body with the packed checker.
 *   node .github/scripts/acc-merge-confidence.ts <velella-offing-x.y.z.tgz>
 */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const tarball = process.argv[2];
assert.ok(tarball, "usage: node .github/scripts/acc-merge-confidence.ts <tarball>");
const root = await mkdtemp(join(tmpdir(), "acc-merge-confidence-"));
const install = join(root, "install");
const remote = join(root, "remote.git");
const repo = join(root, "repo");
const git = (cwd: string, ...args: string[]) => execFileSync("git", args, { cwd, stdio: "pipe" });

try {
  await mkdir(install);
  execFileSync("npm", ["install", "--ignore-scripts", "--no-audit", "--no-fund", resolve(tarball)], { cwd: install });
  const installed = join(install, "node_modules", "@velella", "offing");
  const load = (path: string) => import(pathToFileURL(join(installed, path)).href);

  await mkdir(repo);
  git(root, "init", "-q", "--bare", remote);
  git(repo, "init", "-q", "-b", "main");
  await writeFile(join(repo, "Dockerfile"), "FROM alpine:3.22\nMAINTAINER someone@example.com\n");
  git(repo, "add", ".");
  git(repo, "-c", "user.name=a", "-c", "user.email=a@example.com", "commit", "-qm", "fixture");
  git(repo, "remote", "add", "origin", remote);

  let body = "";
  globalThis.fetch = async (_url, init) => {
    if (init?.method === "GET") return Response.json([]);
    body = (JSON.parse(String(init?.body)) as { body: string }).body;
    return Response.json({ number: 1 });
  };
  const { scanRepository } = await load("dist/src/engine/index.js");
  const { builtInDetectors } = await load("dist/src/detectors/index.js");
  const { publishFixPullRequest } = await load("dist/src/action-fix-pr.js");
  const done = await publishFixPullRequest(await scanRepository(repo, builtInDetectors), {
    repository: "o/r",
    token: "none",
    baseBranch: "main",
  });
  assert.equal(done.status, "opened");

  const { readDocument, checkDocument } = await load("docs/spec/merge-confidence/conformance/check.mjs");
  const document = readDocument(body);
  checkDocument(document);
  assert.ok(document.migrations.length > 0, "the sample pull request names a migration");
  console.log(`acc-merge-confidence: ${JSON.stringify(document)}`);
} finally {
  await rm(root, { recursive: true, force: true });
}
