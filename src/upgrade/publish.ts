// Applies a direct upgrade and publishes it as a ready pull request.
import { lstat, writeFile } from "node:fs/promises";
import { join } from "node:path";

import {
  findPullRequest,
  githubRequest,
  inspectRemoteBranch,
  limitRefusal,
  pushBranch,
  upsertFixPullRequest,
} from "../action-fix-pr.js";
import { record } from "../agent-drivers/result.js";
import { git } from "../fix/git.js";
import { OffingError } from "../offing-error.js";
import type { FileChange, UpgradePlan } from "./direct.js";

export interface UpgradeTarget {
  root: string;
  /** owner/name */
  repository: string;
  token: string;
  apiUrl?: string;
  /** The committer of the upgrade; the checkout's own git identity when absent. */
  identity?: { name: string; email: string };
}

export interface UpgradePullRequest {
  status: "opened" | "updated" | "protected" | "deferred";
  branch: string;
  number?: number;
  url?: string;
  /** Why a pull request limit stopped a new pull request. */
  reason?: string;
}

/** Writes the planned files. A path that is no longer a regular file is refused, so nothing is written through a link. */
export async function writeChanges(root: string, changes: readonly FileChange[]): Promise<void> {
  for (const { path } of changes)
    if (!(await lstat(join(root, path))).isFile())
      throw new OffingError("invalid-argument", `${path} is not a regular file.`);
  for (const { path, after } of changes) await writeFile(join(root, path), after);
}

/** Text from the repository inside a code span, so it cannot mention anyone or add markup. */
function quoted(text: string): string {
  return `\`${text.replace(/[`\r\n\t]+/g, " ").trim()}\``;
}

function renderBody({ name, version, changes, refusals, warnings, note }: UpgradePlan): string {
  const section = (title: string, items: readonly string[]) =>
    items.length === 0 ? [] : ["", `## ${title}`, "", ...items.map((item) => `- ${quoted(item)}`)];
  return [
    `Upgrades ${quoted(name)} to ${quoted(version)}, as requested with \`offing upgrade\`.`,
    ...(note === undefined ? [] : ["", quoted(note)]),
    ...section("Warning: this target has a lifecycle problem", warnings),
    ...section(
      "Changed files",
      changes.map(({ path }) => path),
    ),
    ...section("Left for you", refusals),
    "",
    "Offing did not run your tests; review the diff and the checks before merging.",
  ].join("\n");
}

/** The default branch, after checking that the checkout is clean and is exactly its latest commit. */
async function publishableBase(target: UpgradeTarget, api: { apiUrl: string; repository: string; token: string }) {
  const base = record(await githubRequest(api, "GET", `/repos/${api.repository}`))?.default_branch;
  if (typeof base !== "string") throw new Error(`GitHub named no default branch for ${api.repository}.`);
  if ((await git(target.root, ["status", "--porcelain", "--untracked-files=all"])).trim() !== "")
    throw new OffingError("invalid-argument", "The pull request needs a clean working tree.");
  const remote = (await git(target.root, ["ls-remote", "--refs", "origin", `refs/heads/${base}`])).split("\t")[0];
  if (remote !== (await git(target.root, ["rev-parse", "HEAD"])).trim())
    throw new OffingError("invalid-argument", `Check out the latest ${base} from origin first.`);
  return base;
}

/** Commits on a detached HEAD, so no local branch is created or reset, then restores the checkout. */
async function commitAndPush(
  target: UpgradeTarget,
  changes: readonly FileChange[],
  message: string,
  push: () => Promise<void>,
): Promise<void> {
  const { root, identity } = target;
  const head = (await git(root, ["rev-parse", "--abbrev-ref", "HEAD"])).trim();
  const original = head === "HEAD" ? (await git(root, ["rev-parse", "HEAD"])).trim() : head;
  const author = identity
    ? ["-c", `user.name=${identity.name}`, "-c", `user.email=${identity.email}`, "-c", "commit.gpgsign=false"]
    : [];
  await git(root, ["checkout", "-q", "--detach"]);
  try {
    await writeChanges(root, changes);
    await git(root, ["add", "--", ...changes.map(({ path }) => path)]);
    await git(root, [...author, "commit", "-q", "-m", message]);
    await push();
  } finally {
    // The tree was clean before, so this discards only the files written above.
    await git(root, ["reset", "-q", "--hard"]);
    await git(root, ["checkout", "-q", original]);
  }
}

export async function publishUpgrade(plan: UpgradePlan, target: UpgradeTarget): Promise<UpgradePullRequest> {
  const api = { apiUrl: target.apiUrl ?? "https://api.github.com", repository: target.repository, token: target.token };
  const slug = `${plan.name}-${plan.version}`.replace(/[^a-z0-9._-]+/gi, "-").replace(/\.{2,}/g, ".");
  const branch = `offing/upgrade/${slug.replace(/\.(?:lock)?$/i, "")}`;
  const title = `chore: upgrade ${plan.name} to ${plan.version}`;
  const baseBranch = await publishableBase(target, api);
  const remote = await inspectRemoteBranch(target.root, branch, (commit) => commit.endsWith(`\t${title}`));
  if (!remote.botOwned) return { status: "protected", branch };
  const existing = await findPullRequest(api, branch);
  const reason = await limitRefusal(api, target.root, existing?.merged_at ? undefined : existing);
  if (reason) return { status: "deferred", branch, reason };
  await commitAndPush(target, plan.changes, title, () => pushBranch(target.root, branch, remote));
  const { number, url, status } = await upsertFixPullRequest(
    api,
    { ...api, baseBranch },
    branch,
    renderBody(plan),
    0,
    existing,
    { title },
  );
  return {
    status: status === "opened" ? "opened" : "updated",
    branch,
    ...(number === undefined ? {} : { number }),
    ...(url ? { url } : {}),
  };
}
