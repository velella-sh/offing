/**
 * Keeps one pull request with every deterministic fix the fixers can apply. Everything before the
 * push is local: the scan and the patches never use the network. Only the push and the GitHub API
 * calls that create, update, or close the pull request leave the runner.
 */
import { execFile } from "node:child_process";
import { mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";

import { record } from "./agent-drivers/result.js";
import {
  autoMergeAllowList,
  disableAutoMerge,
  enableAutoMerge,
  plannedFixers,
  type AutoMergeGitHub,
  type AutoMergeOutcome,
} from "./action-auto-merge.js";
import { autopilotCommitter } from "./autopilot/state.js";
import { loadConfig } from "./config.js";
import { openingRefusal, openOffingBranches, windowRefusal } from "./pull-request-limits.js";
import { builtInDetectors } from "./detectors/index.js";
import type { ScanResult } from "./domain.js";
import type { Detector } from "./sdk.js";
import { scanRepository } from "./engine/index.js";
import { planCheckedFixes, type ActionSource } from "./fix/action-inputs.js";
import { renderPatches } from "./fix/index.js";
import type { FilePatch } from "./fix/index.js";
import { FIX_COMMIT_MESSAGE } from "./fix/git.js";
import { FIX_PR_PATCH, FIX_PR_PLAN, renderFixPullRequestBody } from "./fix-pr-body.js";
import {
  buildMergeConfidence,
  MERGE_CONFIDENCE_ARTIFACT,
  targetVersions,
  type MergeConfidence,
} from "./merge-confidence.js";
import { buildReceipt } from "./receipt.js";
import { buildVerifyResult, identifyScan, VERIFY_RESULT_ARTIFACT, type VerifyResult } from "./verify-result.js";
import type { FixPlan } from "./fix/index.js";

const execute = promisify(execFile);

/** The branch the fix pull request lives on. The pull request is found by this head. */
export const FIX_PR_BRANCH = "offing/fixes";
export const FIX_PR_TITLE = "Offing: apply deterministic lifecycle fixes";

const BOT_NAME = "github-actions[bot]";
export const BOT_EMAIL = "41898282+github-actions[bot]@users.noreply.github.com";

export interface FixPullRequestTarget {
  /** The scanned repository root; the scan result's root is used when this is left out. */
  root?: string;
  /** owner/name */
  repository: string;
  token: string;
  /** API origin, for example https://api.github.com. */
  apiUrl?: string;
  /** The branch the pull request targets, normally the repository's default branch. */
  baseBranch: string;
  /** The branch the fixes are committed to; defaults to `offing/fixes`. */
  branch?: string;
  /** The pull request title; defaults to the fix pull request title. */
  title?: string;
  /** A change set planned by the caller, such as a runtime upgrade, instead of the fixers' own. */
  plan?: FixPlan & { note?: string };
  /** The part of the result `plan` was made from by the built-in fixers, when `plan` is one ecosystem's share. */
  plannedFrom?: ScanResult;
  /** The detectors that produced the result, so the verification rescans the same way. */
  detectors?: readonly Detector[];
  /** Add the "Scanned by Offing" line to the pull request body (default true). */
  attribution?: boolean;
  labels?: readonly string[];
  artifactRoot?: string;
  artifactUrl?: string;
  /** The fixer ids whose changes may be merged automatically. Empty or absent leaves auto-merge off. */
  autoMerge?: readonly string[];
  graphqlUrl?: string;
}

export type FixPullRequestStatus = "opened" | "updated" | "closed" | "nothing" | "protected" | "deferred";

export interface FixPullRequestOutcome {
  status: FixPullRequestStatus;
  /** How many findings the applied patches resolved. */
  fixes: number;
  number?: number;
  url?: string;
  artifactPath?: string;
  labelFailure?: string;
  nodeId?: string;
  autoMerge?: AutoMergeOutcome;
  /** Why a pull request limit stopped a new pull request. */
  reason?: string;
}

interface GitHubTarget {
  apiUrl: string;
  repository: string;
  token: string;
}

interface PullRequest {
  number: number;
  state: "open" | "closed";
  merged_at?: string | null;
  html_url?: string;
  node_id?: string;
  draft?: boolean;
  auto_merge?: { enabled_by?: { login?: string } } | null;
  user?: { login?: string };
  body?: string | null;
  head?: { ref?: string; repo?: { full_name?: string } };
}

export async function githubRequest(
  target: GitHubTarget,
  method: string,
  path: string,
  body?: unknown,
): Promise<unknown> {
  const response = await fetch(`${target.apiUrl}${path}`, {
    method,
    headers: {
      authorization: `Bearer ${target.token}`,
      accept: "application/vnd.github+json",
      "x-github-api-version": "2022-11-28",
      ...(body === undefined ? {} : { "content-type": "application/json" }),
    },
    ...(body === undefined ? {} : { body: JSON.stringify(body) }),
  });
  if (!response.ok) throw new Error(`GitHub API ${method} ${path} failed with ${response.status}`);
  return response.json();
}

/** GraphQL sits beside the REST origin; GitHub Enterprise serves it under /api rather than /api/v3. */
function githubGraphql(
  target: GitHubTarget,
  graphqlUrl: string | undefined,
  query: string,
  variables: Record<string, unknown>,
): Promise<unknown> {
  const url = new URL(graphqlUrl ?? target.apiUrl.replace(/\/api\/v3$/u, "/api") + "/graphql");
  return githubRequest({ ...target, apiUrl: url.origin }, "POST", url.pathname, { query, variables });
}

function autoMergeClient(github: GitHubTarget, graphqlUrl: string | undefined): AutoMergeGitHub {
  return {
    repository: github.repository,
    rest: (path) => githubRequest(github, "GET", path),
    graphql: (query, variables) => githubGraphql(github, graphqlUrl, query, variables),
  };
}

/** The one pull request whose head is the fixes branch, open or closed, so a re-run updates it instead of adding another. */
export async function findPullRequest(target: GitHubTarget, branch: string): Promise<PullRequest | undefined> {
  const owner = target.repository.split("/")[0] ?? "";
  const query = new URLSearchParams({
    state: "all",
    head: `${owner}:${branch}`,
    sort: "created",
    direction: "desc",
    per_page: "100",
  });
  const pulls = (await githubRequest(
    target,
    "GET",
    `/repos/${target.repository}/pulls?${query.toString()}`,
  )) as PullRequest[];
  const ours = pulls.filter(
    (pull) =>
      pull.head?.ref === branch && (!pull.head.repo?.full_name || pull.head.repo.full_name === target.repository),
  );
  return ours.find((pull) => pull.state === "open") ?? ours[0];
}

async function git(root: string, args: string[], input?: string): Promise<string> {
  const child = execute("git", args, { cwd: root, maxBuffer: 64 * 1024 * 1024 });
  if (input !== undefined) child.child.stdin?.end(input);
  try {
    return (await child).stdout;
  } catch (error) {
    const stderr = (error as { stderr?: string }).stderr?.trim();
    throw new Error(stderr || (error as Error).message);
  }
}

/** Commits the patches on the fixes branch. The runner's checkout is clean, so a dirty tree means something else is wrong. */
async function applyFixesOnBranch(root: string, branch: string, patches: FilePatch[]): Promise<void> {
  if ((await git(root, ["status", "--porcelain", "--untracked-files=all"])).trim() !== "") {
    throw new Error("fix-pr needs a clean working tree; the checkout has uncommitted changes.");
  }
  const files = [...new Set(patches.map((patch) => patch.path))].sort();
  await git(root, ["checkout", "-q", "-B", branch]);
  await git(root, ["apply", "--whitespace=nowarn", "-"], renderPatches(patches));
  await git(root, ["add", "--", ...files]);
  await git(root, [
    "-c",
    `user.name=${BOT_NAME}`,
    "-c",
    `user.email=${BOT_EMAIL}`,
    "-c",
    "commit.gpgsign=false",
    "commit",
    "-q",
    "-m",
    FIX_COMMIT_MESSAGE,
  ]);
}

interface RemoteBranch {
  sha: string;
  botOwned: boolean;
}

const BOT_COMMIT = [BOT_NAME, BOT_EMAIL, BOT_NAME, BOT_EMAIL, FIX_COMMIT_MESSAGE].join("\t");
const BRANCH_NOTE =
  "Offing left this branch alone because it contains commits it cannot identify as its own. Review the branch before running the fix workflow again.";

async function isShallow(root: string): Promise<boolean> {
  return (await git(root, ["rev-parse", "--is-shallow-repository"])).trim() === "true";
}

export async function inspectRemoteBranch(
  root: string,
  branch: string,
  owned = (commit: string) => commit === BOT_COMMIT,
  base = "HEAD",
): Promise<RemoteBranch> {
  const ref = `refs/heads/${branch}`;
  const output = await git(root, ["ls-remote", "--refs", "origin", ref]);
  const sha = output.trim().split("\t")[0] ?? "";
  if (sha === "") return { sha, botOwned: true };
  // Without the complete history an unseen commit could belong to a contributor.
  if (await isShallow(root)) {
    await git(root, ["fetch", "--unshallow", "--no-tags", "origin"]);
    if (await isShallow(root)) return { sha, botOwned: false };
  }
  await git(root, ["fetch", "--no-tags", "origin", ref]);
  if ((await git(root, ["rev-parse", "FETCH_HEAD"])).trim() !== sha) {
    throw new Error("The fix branch changed during inspection. Retry the workflow.");
  }
  const commits = await git(root, ["log", "--format=%an%x09%ae%x09%cn%x09%ce%x09%s", `${base}..${sha}`]);
  return {
    sha,
    botOwned: commits.split(/\r?\n/).filter(Boolean).every(owned),
  };
}

export async function pushBranch(root: string, branch: string, remote: RemoteBranch, source = "HEAD"): Promise<void> {
  const ref = `refs/heads/${branch}`;
  await git(root, [
    "-c",
    "core.hooksPath=/dev/null",
    "push",
    `--force-with-lease=${ref}:${remote.sha}`,
    "origin",
    `${source}:${ref}`,
  ]);
}

async function protectBranch(github: GitHubTarget, existing?: PullRequest): Promise<FixPullRequestOutcome> {
  if (existing?.state === "open") {
    await githubRequest(github, "POST", `/repos/${github.repository}/issues/${existing.number}/comments`, {
      body: BRANCH_NOTE,
    });
  }
  return { status: "protected", fixes: 0 };
}

/** With no fixes left, closes the open fix pull request, if its branch is still bot-owned. */
async function closeStaleFixPullRequest(
  github: GitHubTarget,
  root: string,
  branch: string,
): Promise<FixPullRequestOutcome> {
  const existing = await findPullRequest(github, branch);
  if (existing?.state === "open") {
    if (!(await inspectRemoteBranch(root, branch)).botOwned) return protectBranch(github, existing);
    await githubRequest(github, "PATCH", `/repos/${github.repository}/pulls/${existing.number}`, { state: "closed" });
    return {
      status: "closed",
      fixes: 0,
      number: existing.number,
      ...(existing.html_url ? { url: existing.html_url } : {}),
    };
  }
  return { status: "nothing", fixes: 0 };
}

/** Why the `pullRequests` limits of the checkout forbid opening this pull request; an open one is always refreshed. */
export async function limitRefusal(
  github: GitHubTarget,
  root: string,
  existing: PullRequest | undefined,
): Promise<string | undefined> {
  if (existing?.state === "open") return undefined;
  const limits = (await loadConfig(root))?.pullRequests;
  return openingRefusal(limits, github.repository, (path) => githubRequest(github, "GET", path));
}

/** Updates (or reopens) the fix pull request for the branch, or opens a new one. */
export async function upsertFixPullRequest(
  github: GitHubTarget,
  target: FixPullRequestTarget,
  branch: string,
  body: string,
  fixes: number,
  existing: PullRequest | undefined,
  details: { title: string; draft?: boolean } = { title: FIX_PR_TITLE },
): Promise<FixPullRequestOutcome> {
  // A closed pull request is reopened, but a merged one cannot be: the next run opens a new pull request instead.
  if (existing && (existing.state === "open" || !existing.merged_at)) {
    await githubRequest(github, "PATCH", `/repos/${github.repository}/pulls/${existing.number}`, {
      title: details.title,
      body,
      ...(existing.state === "open" ? {} : { state: "open" }),
    });
    return {
      status: "updated",
      fixes,
      number: existing.number,
      ...(existing.node_id ? { nodeId: existing.node_id } : {}),
      ...(existing.html_url ? { url: existing.html_url } : {}),
    };
  }

  const created = (await githubRequest(github, "POST", `/repos/${github.repository}/pulls`, {
    ...details,
    head: branch,
    base: target.baseBranch,
    body,
  })) as { number: number; html_url?: string; node_id?: string };
  return {
    status: "opened",
    fixes,
    number: created.number,
    ...(created.node_id ? { nodeId: created.node_id } : {}),
    ...(created.html_url ? { url: created.html_url } : {}),
  };
}

const autopilotMarker = "<!-- offing-autopilot-wave -->";
const autopilotIdentity = [
  autopilotCommitter.name,
  autopilotCommitter.email,
  autopilotCommitter.name,
  autopilotCommitter.email,
  "",
].join("\t");

function ownedAutopilotCommit(commit: string): boolean {
  return (
    commit.startsWith(autopilotIdentity) &&
    /^chore: (apply Autopilot codemods|(?:claude|replay) Autopilot turn [1-9]\d*)$/u.test(
      commit.slice(autopilotIdentity.length),
    )
  );
}

async function setDraft(github: GitHubTarget, graphqlUrl: string | undefined, pull: PullRequest, draft: boolean) {
  if (pull.draft === draft) return;
  if (!pull.node_id) throw new Error("Missing node ID for the Autopilot pull request.");
  const operation = draft ? "convertPullRequestToDraft" : "markPullRequestReadyForReview";
  const type = draft ? "ConvertPullRequestToDraftInput" : "MarkPullRequestReadyForReviewInput";
  const query = `mutation($input: ${type}!) { ${operation}(input: $input) { pullRequest { isDraft } } }`;
  const response = record(await githubGraphql(github, graphqlUrl, query, { input: { pullRequestId: pull.node_id } }));
  const changed = record(record(record(response?.data)?.[operation])?.pullRequest);
  if (changed?.isDraft !== draft) throw new Error("GitHub did not change the Autopilot pull request draft status.");
}

function ownedAutopilotPull(pull: PullRequest): boolean {
  return pull.user?.login === BOT_NAME && pull.body?.startsWith(autopilotMarker) === true;
}

function reusableAutopilotPull(pull: PullRequest | undefined, draft: boolean) {
  // Reopening a previously ready pull request would briefly expose red edits as ready.
  return draft && pull?.state === "closed" && !pull.draft ? undefined : pull;
}

interface AutopilotPullRequestTarget extends GitHubTarget {
  root: string;
  baseBranch: string;
  base: string;
  wave: number;
  /** Set when `pullRequests.groupBy` splits the wave. */
  ecosystem?: string;
  graphqlUrl?: string;
}

/** Update the reviewed wave branch by lease and leave branches with human commits untouched. */
export async function reconcileAutopilotPullRequest(
  target: AutopilotPullRequestTarget,
  proposal?: { head: string; draft: boolean; body: string },
): Promise<FixPullRequestOutcome> {
  const suffix = target.ecosystem === undefined ? "" : `-${target.ecosystem}`;
  const branch = `offing/autopilot/${target.wave}${suffix}`;
  const existing = await findPullRequest(target, branch);
  if (!proposal && existing?.state !== "open") return { status: "nothing", fixes: 0 };
  const remote = await inspectRemoteBranch(target.root, branch, ownedAutopilotCommit, target.base);
  if (!remote.botOwned || (existing && !ownedAutopilotPull(existing))) {
    return protectBranch(target, existing);
  }
  if (!proposal) return closeAutopilotPull(target, existing);
  const tracked = reusableAutopilotPull(existing, proposal.draft);
  const reason = await limitRefusal(target, target.root, tracked);
  if (reason) return { status: "deferred", fixes: 0, reason };
  if (existing?.state === "open" && proposal.draft) await setDraft(target, target.graphqlUrl, existing, true);
  await pushBranch(target.root, branch, remote, proposal.head);
  const outcome = await upsertFixPullRequest(
    target,
    target,
    branch,
    autopilotMarker + "\n" + proposal.body,
    0,
    tracked,
    {
      title: `Offing Autopilot: wave ${target.wave}${suffix && ` (${target.ecosystem})`}`,
      draft: proposal.draft,
    },
  );
  if (tracked && outcome.status === "updated" && !proposal.draft)
    await setDraft(target, target.graphqlUrl, tracked, false);
  return outcome;
}

async function closeAutopilotPull(
  target: GitHubTarget,
  existing: PullRequest | undefined,
): Promise<FixPullRequestOutcome> {
  if (existing?.state !== "open") return { status: "nothing", fixes: 0 };
  await githubRequest(target, "PATCH", `/repos/${target.repository}/pulls/${existing.number}`, { state: "closed" });
  return {
    status: "closed",
    fixes: 0,
    number: existing.number,
    ...(existing.html_url ? { url: existing.html_url } : {}),
  };
}

async function applyLabels(
  github: GitHubTarget,
  number: number | undefined,
  labels?: readonly string[],
): Promise<string | undefined> {
  if (number === undefined || !labels?.length) return undefined;
  try {
    await githubRequest(github, "POST", `/repos/${github.repository}/issues/${number}/labels`, { labels });
    return undefined;
  } catch (error) {
    return error instanceof Error ? error.message : String(error);
  }
}

async function writeArtifacts(
  root: string,
  verification: VerifyResult,
  confidence: MergeConfidence,
  plan: FixPlan,
): Promise<string> {
  const directory = await mkdtemp(join(root, "offing-fix-pr-"));
  await Promise.all([
    writeFile(join(directory, VERIFY_RESULT_ARTIFACT), JSON.stringify(verification, null, 2) + "\n"),
    writeFile(join(directory, MERGE_CONFIDENCE_ARTIFACT), JSON.stringify(confidence, null, 2) + "\n"),
    writeFile(join(directory, FIX_PR_PATCH), renderPatches(plan.patches)),
    writeFile(
      join(directory, FIX_PR_PLAN),
      JSON.stringify(
        {
          patches: plan.patches.map(({ fixer, path }) => ({ fixer, path })),
          refusals: plan.refusals,
        },
        null,
        2,
      ) + "\n",
    ),
  ]);
  return directory;
}

/** Commits the plan on the fixes branch, rescans, and describes the difference. Nothing leaves the runner here. */
async function commitAndVerify(result: ScanResult, target: FixPullRequestTarget, branch: string, plan: FixPlan) {
  const root = target.root ?? result.root;
  const before = await identifyScan(result);
  await applyFixesOnBranch(root, branch, plan.patches);
  const after = await identifyScan(await scanRepository(root, target.detectors ?? builtInDetectors));
  const receipt = buildReceipt(before, after);
  const verification = buildVerifyResult(receipt, before, after);
  const resolved = new Set(receipt.resolved.map(({ id }) => id));
  const confidence = buildMergeConfidence({
    asOf: result.asOf ?? (result.scannedAt.slice(0, 10) || new Date().toISOString().slice(0, 10)),
    targets: await targetVersions(root, plan.patches),
    receipt,
  });
  const body = renderFixPullRequestBody({
    fixed: before.findings.filter(({ id }) => resolved.has(id)),
    patches: plan.patches,
    refusals: plan.refusals,
    ...(plan.note ? { note: plan.note } : {}),
    receipt,
    verification,
    confidence,
    attribution: target.attribution ?? true,
    ...(target.artifactUrl ? { artifactUrl: target.artifactUrl } : {}),
  });
  return { verification, confidence, body, fixes: resolved.size, head: after.identity?.commit ?? "" };
}

/** The outcome that ends a publication before anything is committed, or undefined when it may go on. */
async function publicationStop(
  github: GitHubTarget,
  root: string,
  remote: RemoteBranch,
  existing: PullRequest | undefined,
  merging: AutoMergeGitHub,
  allowed: readonly string[],
): Promise<FixPullRequestOutcome | undefined> {
  if (!remote.botOwned) {
    // Someone else's commits are unverified, so auto-merge this bot turned on must not carry them in.
    await disableAutoMerge(merging, existing, allowed.length ? undefined : { bot: BOT_NAME });
    return protectBranch(github, existing);
  }
  const reason = await limitRefusal(github, root, existing?.merged_at ? undefined : existing);
  return reason ? { status: "deferred", fixes: 0, reason } : undefined;
}

async function pullRequestPlan(result: ScanResult, target: FixPullRequestTarget) {
  if (target.plan) {
    const custom = target.plannedFrom === undefined;
    return { plan: target.plan, plannedFrom: target.plannedFrom ?? result, custom };
  }
  const { plan, plannedFrom, held } = await planCheckedFixes(result, target);
  for (const line of held) console.log(line);
  return { plan, plannedFrom, custom: false };
}

export async function publishFixPullRequest(
  result: ScanResult,
  target: FixPullRequestTarget,
): Promise<FixPullRequestOutcome> {
  const root = target.root ?? result.root;
  const branch = target.branch ?? FIX_PR_BRANCH;
  const github: GitHubTarget = {
    apiUrl: target.apiUrl ?? "https://api.github.com",
    repository: target.repository,
    token: target.token,
  };
  const { plan, plannedFrom, custom } = await pullRequestPlan(result, target);
  if (plan.patches.length === 0) return closeStaleFixPullRequest(github, root, branch);

  const remote = await inspectRemoteBranch(root, branch);
  const existing = await findPullRequest(github, branch);
  const merging = autoMergeClient(github, target.graphqlUrl);
  const allowed = target.autoMerge ?? [];
  const stopped = await publicationStop(github, root, remote, existing, merging, allowed);
  if (stopped) return stopped;
  const contributed = await plannedFixers(plannedFrom, plan, allowed, custom);
  const { verification, confidence, body, fixes, head } = await commitAndVerify(result, target, branch, plan);
  const artifactPath = target.artifactRoot
    ? await writeArtifacts(target.artifactRoot, verification, confidence, plan)
    : undefined;
  // Auto-merge approved the old content; the new content has to earn it again.
  await disableAutoMerge(merging, existing);
  await pushBranch(root, branch, remote);
  const done = await upsertFixPullRequest(github, target, branch, body, fixes, existing, {
    title: target.title ?? FIX_PR_TITLE,
  });
  const labelFailure = await applyLabels(github, done.number, target.labels);
  const window = (await loadConfig(root))?.pullRequests?.window;
  const pull = { nodeId: done.nodeId, baseBranch: target.baseBranch, window };
  const autoMerge = await enableAutoMerge(merging, pull, allowed, { verification, head, fixers: contributed });
  return {
    ...done,
    ...(autoMerge ? { autoMerge } : {}),
    ...(artifactPath ? { artifactPath } : {}),
    ...(labelFailure ? { labelFailure } : {}),
  };
}

const FIX_BRANCH = /^offing\/fixes(?:-[a-z0-9._-]+)?$/i;

/** One pull request, or with `pullRequests.groupBy: "ecosystem"` one per detector that has a fix. */
export async function publishGroupedFixes(
  result: ScanResult,
  target: FixPullRequestTarget,
): Promise<FixPullRequestOutcome[]> {
  const root = target.root ?? result.root;
  const limits = (await loadConfig(root))?.pullRequests;
  // A runtime upgrade is one ecosystem already.
  if (target.plan || limits?.groupBy !== "ecosystem") return [await publishFixPullRequest(result, target)];
  const groups = await ecosystemPlans(result, target);
  const artifactRoot =
    target.artifactRoot && groups.length
      ? await mkdtemp(join(target.artifactRoot, "offing-fix-prs-"))
      : target.artifactRoot;
  const outcomes = await closeOtherFixPullRequests(
    result,
    target,
    groups.map(({ branch }) => branch),
    windowRefusal(limits.window, new Date()) === undefined,
  );
  const start = (await git(root, ["rev-parse", "--abbrev-ref", "HEAD"])).trim();
  const original = start === "HEAD" ? (await git(root, ["rev-parse", "HEAD"])).trim() : start;
  for (const { ecosystem, branch, plannedFrom, plan } of groups) {
    const title = `${target.title ?? FIX_PR_TITLE} (${ecosystem})`;
    const share = { ...target, branch, title, plan, plannedFrom, ...(artifactRoot ? { artifactRoot } : {}) };
    const done = await publishFixPullRequest(result, share);
    outcomes.push(artifactRoot && done.artifactPath ? { ...done, artifactPath: artifactRoot } : done);
    // Every group starts from the same commit, not from the previous group's branch.
    await git(root, ["checkout", "-q", original]);
  }
  return outcomes.length ? outcomes : [{ status: "nothing", fixes: 0 }];
}

async function ecosystemPlans(result: ScanResult, source: ActionSource) {
  const groups = [];
  for (const ecosystem of [...new Set(result.findings.map(({ detector }) => detector))].sort()) {
    const share = { ...result, findings: result.findings.filter(({ detector }) => detector === ecosystem) };
    const { plan, plannedFrom, held } = await planCheckedFixes(share, source);
    for (const line of held) console.log(line);
    if (plan.patches.length) groups.push({ ecosystem, branch: `${FIX_PR_BRANCH}-${ecosystem}`, plannedFrom, plan });
  }
  return groups;
}

/** Closes open fix pull requests no group replaces. The combined one stays while no replacement may be opened. */
async function closeOtherFixPullRequests(
  result: ScanResult,
  target: FixPullRequestTarget,
  wanted: readonly string[],
  mayOpen: boolean,
): Promise<FixPullRequestOutcome[]> {
  const root = target.root ?? result.root;
  const apiUrl = target.apiUrl ?? "https://api.github.com";
  const github = { apiUrl, repository: target.repository, token: target.token };
  const open = await openOffingBranches(github.repository, (path) => githubRequest(github, "GET", path));
  const outcomes: FixPullRequestOutcome[] = [];
  for (const branch of open) {
    if (!FIX_BRANCH.test(branch) || wanted.includes(branch)) continue;
    if (branch === FIX_PR_BRANCH && wanted.length && !mayOpen) continue;
    outcomes.push(await closeStaleFixPullRequest(github, root, branch));
  }
  return outcomes;
}

type Environment = Record<string, string | undefined>;

interface ActionReporting {
  commandValue(value: string): string;
  setOutput(name: string, value: string): Promise<void>;
  writeSummary(body: string): Promise<void>;
}

function fixPublicationSkip(env: Environment, baseBranch: string, fork: boolean): string | undefined {
  const eventName = env.GITHUB_EVENT_NAME;
  if (fork) return "Fix pull requests are skipped for forks.";
  if (eventName !== "schedule" && eventName !== "workflow_dispatch") {
    return `fix-pr runs on schedule and workflow_dispatch events; this run is ${eventName ?? "not a GitHub Actions event"}.`;
  }
  const ref = env.GITHUB_REF;
  if (ref && ref !== `refs/heads/${baseBranch}`) return "Run the workflow from the repository default branch.";
  return undefined;
}

function fixPublicationMessage(done: FixPullRequestOutcome): string {
  switch (done.status) {
    case "deferred":
      return `Offing opened no fix pull request: ${done.reason}`;
    case "protected":
      return "Offing left the fix branch alone because it could not verify that every commit was bot-owned.";
    case "nothing":
      return "Offing found no deterministic fixes; it opened no pull request and had none to close.";
    case "closed":
      return `Offing closed fix pull request #${done.number}: nothing is left to fix.`;
    default:
      return `Offing ${done.status} fix pull request #${done.number} with ${done.fixes} deterministic fix${done.fixes === 1 ? "" : "es"}.`;
  }
}

function fixPublicationFailure(message: string): string {
  if (/protected branch|branch protection|denying non-fast-forward|GH006|GH013/i.test(message)) {
    return "Branch protection rejected the fix branch update. Offing left the pull request alone.";
  }
  if (/create or update workflow|workflows? permission/i.test(message)) {
    return "The token cannot change workflow files. Use a token with the workflows write permission.";
  }
  if (/\b40[13]\b|permission|not authorized|access denied/i.test(message)) {
    return "The token or checkout credentials did not grant the writes needed for the fix pull request.";
  }
  return "Offing could not publish the fix pull request. See the job log for the operation that failed.";
}

function fixPublicationTarget(env: Environment, root: string, baseBranch: string): FixPullRequestTarget | undefined {
  const token = env["INPUT_GITHUB-TOKEN"];
  const repository = env.GITHUB_REPOSITORY;
  if (!token || !repository) return undefined;
  const artifactUrl =
    env.GITHUB_SERVER_URL && env.GITHUB_RUN_ID
      ? `${env.GITHUB_SERVER_URL}/${repository}/actions/runs/${env.GITHUB_RUN_ID}#artifacts`
      : undefined;
  return {
    root,
    repository,
    token,
    apiUrl: env.GITHUB_API_URL ?? "https://api.github.com",
    baseBranch,
    attribution: env.INPUT_ATTRIBUTION !== "false",
    labels: [
      ...new Set(
        (env["INPUT_FIX-PR-LABELS"] ?? "")
          .split(",")
          .map((label) => label.trim())
          .filter(Boolean),
      ),
    ],
    artifactRoot: env.RUNNER_TEMP || tmpdir(),
    ...(artifactUrl ? { artifactUrl } : {}),
  };
}

function summary(reporting: ActionReporting, message: string): Promise<void> {
  return reporting.writeSummary(`\n### Offing fix pull request\n\n${message.replace(/[\r\n]+/g, " ")}\n`);
}

async function reportFixPublication(done: FixPullRequestOutcome, reporting: ActionReporting): Promise<void> {
  const message = fixPublicationMessage(done);
  console.log(message);
  if (done.labelFailure) {
    console.log(
      `::warning title=Offing could not add the fix pull request labels::${reporting.commandValue(done.labelFailure)}`,
    );
  }
  const merge = done.autoMerge ? ` Auto-merge ${done.autoMerge.enabled ? "on" : "off"}: ${done.autoMerge.reason}` : "";
  if (merge) console.log(merge.trim());
  await summary(reporting, message + (done.labelFailure ? " The requested labels could not be added." : "") + merge);
}

async function withAutoMerge(target: FixPullRequestTarget, env: Environment): Promise<FixPullRequestTarget> {
  return {
    ...target,
    autoMerge: await autoMergeAllowList(env["INPUT_AUTO-MERGE"], target.root ?? "."),
    ...(env.GITHUB_GRAPHQL_URL ? { graphqlUrl: env.GITHUB_GRAPHQL_URL } : {}),
  };
}

/** With `fix-runtime`, the runtime upgrade's branch, title and change set replace those of the fixes pull request. */
async function withRuntime(
  target: FixPullRequestTarget,
  result: ScanResult,
  runtime: string,
): Promise<FixPullRequestTarget> {
  if (runtime === "") return target;
  const { isUpgradeRuntime, planRuntimeUpgrade, UPGRADE_RUNTIMES } = await import("./fix/runtime-upgrade.js");
  if (!isUpgradeRuntime(runtime)) throw new Error(`fix-runtime needs one of: ${UPGRADE_RUNTIMES.join(", ")}.`);
  const plan = await planRuntimeUpgrade(result.root, runtime, result.asOf ?? result.scannedAt.slice(0, 10));
  console.log(plan.note);
  for (const { path, line, reason } of plan.refusals) console.log(`${path}:${line}: ${reason}`);
  return { ...target, plan, branch: `offing/runtime-${runtime}`, title: `Offing: upgrade the ${runtime} runtime` };
}

/** The outputs name one pull request: the first that was opened or updated. */
async function setFixOutputs(outcomes: FixPullRequestOutcome[], reporting: ActionReporting): Promise<void> {
  const done = outcomes.find(({ status }) => status === "opened" || status === "updated") ?? outcomes[0];
  if (!done) return;
  if (done.artifactPath) await reporting.setOutput("fix-pr-artifact-path", done.artifactPath);
  if (done.number !== undefined) await reporting.setOutput("fix-pr-number", String(done.number));
  if (done.url) await reporting.setOutput("fix-pr-url", done.url);
}

/** A publication failure warns and records a reason without changing the scan outcome. */
export async function publishActionFixes(
  result: ScanResult,
  env: Environment,
  repository: { default_branch?: string; fork?: boolean } | undefined,
  fork: boolean,
  reporting: ActionReporting,
): Promise<void> {
  const runtime = env["INPUT_FIX-RUNTIME"] ?? "";
  if (env["INPUT_FIX-PR"] !== "true" && runtime === "") return;
  const baseBranch = repository?.default_branch || env.GITHUB_REF_NAME || "main";
  const skipped = fixPublicationSkip(env, baseBranch, fork || repository?.fork === true);
  const target = fixPublicationTarget(env, result.root, baseBranch);
  if (skipped || !target) {
    const reason = skipped ?? "fix-pr needs a token and GITHUB_REPOSITORY.";
    console.log(`::notice title=Offing fix pull request skipped::${reporting.commandValue(reason)}`);
    await summary(reporting, reason);
    return;
  }
  try {
    const publication = await withAutoMerge(await withRuntime(target, result, runtime), env);
    const outcomes = await publishGroupedFixes(result, publication);
    await setFixOutputs(outcomes, reporting);
    for (const done of outcomes) await reportFixPublication(done, reporting);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    console.log(`::warning title=Offing could not publish the fix pull request::${reporting.commandValue(message)}`);
    await summary(reporting, fixPublicationFailure(message));
  }
}
