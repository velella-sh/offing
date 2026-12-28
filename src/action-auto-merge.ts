/**
 * Turns on GitHub's own auto-merge for a verified fix pull request. Offing never calls the merge
 * endpoint: GitHub merges only when the base branch's required checks and reviews pass. Every doubt
 * leaves the pull request for a person.
 */
import { record } from "./agent-drivers/result.js";
import { loadConfig } from "./config.js";
import type { ScanResult } from "./domain.js";
import { fixers, planFixReport, type FixPlan } from "./fix/index.js";
import { ACTION_SWAP } from "./fix/github-actions.js";
import { windowRefusal, type PullRequestWindow } from "./pull-request-limits.js";
import { isGitCommit, type VerifyResult } from "./verify-result.js";

/** The two calls auto-merge needs; the fix publisher owns the network. */
export interface AutoMergeGitHub {
  repository: string;
  rest(path: string): Promise<unknown>;
  graphql(query: string, variables: Record<string, unknown>): Promise<unknown>;
}

interface AutoMergePull {
  state: string;
  node_id?: string;
  auto_merge?: { enabled_by?: { login?: string } } | null;
}

export interface AutoMergeOutcome {
  enabled: boolean;
  reason: string;
}

export interface AutoMergeEvidence {
  /** Built by this run from its own two scans, never read back from the pull request. */
  verification: VerifyResult;
  /** The commit this run pushed. */
  head: string;
  /** Every fixer that contributed to the change set. */
  fixers: readonly string[];
}

/** Why the evidence does not allow a merge, or undefined when it does. */
export function autoMergeRefusal(allowed: readonly string[], evidence: AutoMergeEvidence): string | undefined {
  const { verification, head, fixers } = evidence;
  const { before, after } = verification;
  if (!isGitCommit(before.commit) || !isGitCommit(after.commit) || before.commit === after.commit) {
    return "the receipt does not name the commits before and after the fix.";
  }
  if (after.commit !== head) return "the receipt does not describe the pushed commit.";
  if (verification.resolved.length === 0) return "the receipt resolves no finding.";
  if (verification.verdict !== "passed") return "the receipt verdict is failed: findings remain or are new.";
  const refused = fixers.filter((fixer) => !allowed.includes(fixer));
  if (fixers.length === 0 || refused.length > 0) {
    return `the allow list does not cover every change: ${refused.join(", ") || "no fixer is named"}.`;
  }
  return undefined;
}

/** The fixers behind a plan. Codemods sharing a file are one patch with one label, so ask which subset rebuilds it. */
export async function contributingFixers(
  plan: FixPlan,
  allowed: readonly string[],
  replan: ((fixers: readonly string[]) => Promise<FixPlan>) | undefined,
): Promise<string[]> {
  const labels = [...new Set(plan.patches.map((patch) => patch.fixer))].sort();
  if (!replan) return labels;
  const diffs = (from: FixPlan) => JSON.stringify(from.patches.map(({ path, diff }) => [path, diff]));
  return diffs(await replan(allowed)) === diffs(plan) ? labels : [...labels, "a fixer outside the list"];
}

/** The `auto-merge` input, else `autoMerge` in .offing.json of the default branch this run checked out. */
export async function autoMergeAllowList(input: string | undefined, root: string): Promise<string[]> {
  const named = (input ?? "")
    .split(",")
    .map((fixer) => fixer.trim())
    .filter(Boolean);
  return named.length ? named : ((await loadConfig(root))?.autoMerge ?? []);
}

/** Ask this before the edits land, while the files still read as they were planned. */
export function plannedFixers(
  result: ScanResult,
  plan: FixPlan,
  allowed: readonly string[],
  custom: boolean,
): Promise<string[]> {
  const replan = (ids: readonly string[]) =>
    planFixReport(
      result,
      fixers.filter(({ id }) => ids.includes(id)),
    );
  if (!allowed.length) return Promise.resolve([]);
  // A successor is another publisher's code with the same secrets, so a person reviews it.
  const swapped = result.findings.some(
    ({ id, replacement }) => ACTION_SWAP.test(replacement ?? "") && !plan.refusals.some((r) => r.findingId === id),
  );
  return contributingFixers(plan, allowed, custom ? undefined : replan).then((ids) =>
    swapped ? [...ids, "an action replacement"] : ids,
  );
}

/** A branch without a required status check would let auto-merge ignore red tests. */
async function requiresChecks(github: AutoMergeGitHub, branch: string): Promise<boolean> {
  const repository = `/repos/${github.repository}`;
  const name = branch.split("/").map(encodeURIComponent).join("/");
  const rules = await github.rest(`${repository}/rules/branches/${name}`);
  if (Array.isArray(rules) && rules.some((rule) => record(rule)?.type === "required_status_checks")) return true;
  const protection = record(record(await github.rest(`${repository}/branches/${name}`))?.protection);
  const checks = record(protection?.required_status_checks);
  if (protection?.enabled !== true || checks?.enforcement_level === "off") return false;
  return [checks?.contexts, checks?.checks].some((list) => Array.isArray(list) && list.length > 0);
}

async function mutate(
  github: AutoMergeGitHub,
  operation: "enablePullRequestAutoMerge" | "disablePullRequestAutoMerge",
  input: Record<string, unknown>,
): Promise<void> {
  const type = operation[0]?.toUpperCase() + operation.slice(1) + "Input";
  const query = `mutation($input: ${type}!) { ${operation}(input: $input) { pullRequest { number } } }`;
  const response = record(await github.graphql(query, { input }));
  if (record(record(response?.data)?.[operation])?.pullRequest) return;
  const errors = response?.errors;
  const message = Array.isArray(errors) ? record(errors[0])?.message : undefined;
  throw new Error(typeof message === "string" ? message : "GitHub did not change auto-merge.");
}

/**
 * Turns off auto-merge that approved other content. Throws when GitHub keeps it on, so nothing is pushed.
 * `ownedOnly` leaves a person's own choice alone when this run publishes nothing.
 */
export async function disableAutoMerge(
  github: AutoMergeGitHub,
  pull: AutoMergePull | undefined,
  ownedOnly?: { bot: string },
): Promise<void> {
  if (pull?.state !== "open" || !pull.auto_merge) return;
  if (ownedOnly && pull.auto_merge.enabled_by?.login !== ownedOnly.bot) return;
  await mutate(github, "disablePullRequestAutoMerge", {
    pullRequestId: pull.node_id,
  });
}

export async function enableAutoMerge(
  github: AutoMergeGitHub,
  pull: {
    nodeId: string | undefined;
    baseBranch: string;
    window: PullRequestWindow | undefined;
  },
  allowed: readonly string[],
  evidence: AutoMergeEvidence,
): Promise<AutoMergeOutcome | undefined> {
  if (allowed.length === 0) return undefined;
  // An open pull request is refreshed at any hour, but it may only be set to merge inside the window.
  const refusal = autoMergeRefusal(allowed, evidence) ?? windowRefusal(pull.window, new Date());
  if (refusal) return { enabled: false, reason: refusal };
  try {
    if (!(await requiresChecks(github, pull.baseBranch))) {
      return {
        enabled: false,
        reason: `${pull.baseBranch} has no required status check.`,
      };
    }
    const settings = record(await github.rest(`/repos/${github.repository}`));
    let mergeMethod = "SQUASH";
    if (settings?.allow_squash_merge === false) {
      mergeMethod = settings.allow_merge_commit === false ? "REBASE" : "MERGE";
    }
    await mutate(github, "enablePullRequestAutoMerge", {
      pullRequestId: pull.nodeId,
      expectedHeadOid: evidence.head,
      mergeMethod,
    });
    return {
      enabled: true,
      reason: "GitHub merges it when the required checks and reviews pass.",
    };
  } catch (error) {
    return {
      enabled: false,
      reason: error instanceof Error ? error.message : String(error),
    };
  }
}
