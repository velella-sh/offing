/**
 * One ready pull request per repository for workflows broken by the Node 20 removal: `offing fix --actions --pr`,
 * `offing fleet <organization> --actions --pr` and the Action's `actions-rescue` input all end here.
 */
import { execFile } from "node:child_process";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";

import { BOT_EMAIL, githubRequest, publishFixPullRequest } from "./action-fix-pr.js";
import type { FixPullRequestOutcome } from "./action-fix-pr.js";
import { record } from "./agent-drivers/result.js";
import { githubActionsDetector } from "./detectors/github-actions.js";
import { builtInDetectors } from "./detectors/index.js";
import type { ScanResult } from "./domain.js";
import type { Detector } from "./sdk.js";
import { scanRepository } from "./engine/index.js";
import { matches } from "./fleet/index.js";
import { githubFleetHost } from "./fleet/remote.js";
import { planCheckedFixes, type ActionSource } from "./fix/action-inputs.js";
import type { FixPlan, FixRefusal } from "./fix/index.js";
import { OffingError } from "./offing-error.js";

const execute = promisify(execFile);

export const RESCUE_DETECTORS = [githubActionsDetector];
export const RESCUE_BRANCH = "offing/actions-rescue";
export const RESCUE_TITLE = "Offing: rescue GitHub Actions workflows";

export interface RescueAccess {
  /** A token that may write contents, pull requests and workflows. `GITHUB_TOKEN` of a run cannot write workflows. */
  token: string;
  apiUrl?: string;
  /** Git server origin, for example https://github.com. */
  origin?: string;
  attribution?: boolean;
}

export interface RescueOutcome extends FixPullRequestOutcome {
  repository: string;
  refusals: FixRefusal[];
}

async function git(root: string, ...args: string[]): Promise<string> {
  const { stdout } = await execute("git", args, { cwd: root, maxBuffer: 64 * 1024 * 1024 });
  return stdout.trim();
}

/** The `owner/name` of a checkout's origin remote on the expected Git server. */
export function originRepository(url: string, origin = "https://github.com"): string | undefined {
  const host = new URL(origin).host.replaceAll(".", "\\.");
  const pattern = new RegExp(`^(?:https://(?:[^@/]+@)?|ssh://git@|git@)${host}[/:]([\\w.-]+/[\\w.-]+?)(?:\\.git)?/?$`);
  return pattern.exec(url)?.[1];
}

/** Refuses a checkout whose pull request would carry, or whose fix branch would discard, commits of the user. */
async function assertPublishable(root: string, baseBranch: string, branch = RESCUE_BRANCH): Promise<void> {
  if ((await git(root, "rev-parse", "--show-prefix")) !== "") {
    throw new OffingError("invalid-argument", "Run the rescue from the repository root.");
  }
  if ((await git(root, "status", "--porcelain", "--untracked-files=all")) !== "") {
    throw new OffingError("invalid-argument", "Commit or remove local changes before the rescue.");
  }
  const remote = (await git(root, "ls-remote", "--refs", "origin", `refs/heads/${baseBranch}`)).split("\t")[0];
  if (remote !== (await git(root, "rev-parse", "HEAD"))) {
    throw new OffingError("invalid-argument", `Check out the latest ${baseBranch} from origin before the rescue.`);
  }
  if ((await git(root, "branch", "--list", branch)) === "") return;
  const authors = await git(root, "log", "--format=%ce", `HEAD..refs/heads/${branch}`);
  if (authors.split("\n").some((email) => email !== "" && email !== BOT_EMAIL)) {
    throw new OffingError("invalid-argument", `The local ${branch} branch has commits of its own.`);
  }
}

/** What one pull request of a checkout carries. */
export interface CheckoutPublication {
  branch: string;
  title: string;
  detectors?: readonly Detector[];
  plan: (result: ScanResult, source: ActionSource) => Promise<FixPlan & { note?: string }>;
}

const RESCUE: CheckoutPublication = {
  branch: RESCUE_BRANCH,
  title: RESCUE_TITLE,
  detectors: RESCUE_DETECTORS,
  plan: async (result, source) => (await planCheckedFixes(result, source)).plan,
};

/** Opens or updates one pull request of a checked out repository, then restores the checkout. */
export async function rescueCheckout(
  root: string,
  repository: string,
  access: RescueAccess,
  publication: CheckoutPublication = RESCUE,
): Promise<RescueOutcome> {
  const { branch, title, detectors } = publication;
  const apiUrl = access.apiUrl ?? "https://api.github.com";
  const target = { apiUrl, repository, token: access.token };
  const baseBranch = record(await githubRequest(target, "GET", `/repos/${repository}`))?.default_branch;
  if (typeof baseBranch !== "string") throw new Error(`GitHub named no default branch for ${repository}.`);
  await assertPublishable(root, baseBranch, branch);
  const head = await git(root, "rev-parse", "--abbrev-ref", "HEAD");
  const original = head === "HEAD" ? await git(root, "rev-parse", "HEAD") : head;
  const result = await scanRepository(root, detectors ? [...detectors] : builtInDetectors, { noCache: true });
  const plan = await publication.plan(result, target);
  try {
    const outcome = await publishFixPullRequest(result, {
      ...target,
      root,
      baseBranch,
      branch,
      title,
      ...(detectors ? { detectors } : {}),
      plan,
      attribution: access.attribution ?? true,
    });
    return { ...outcome, repository, refusals: plan.refusals };
  } finally {
    await git(root, "checkout", "-q", original);
  }
}

/** Git reads the credential from the environment, so it is never written to disk or placed in an argument list. */
function authenticate(origin: string, token: string): () => void {
  const saved = { ...process.env };
  process.env.GIT_CONFIG_COUNT = "1";
  process.env.GIT_CONFIG_KEY_0 = `http.${origin}/.extraheader`;
  process.env.GIT_CONFIG_VALUE_0 = `Authorization: Basic ${Buffer.from(`x-access-token:${token}`).toString("base64")}`;
  return () => {
    for (const name of ["GIT_CONFIG_COUNT", "GIT_CONFIG_KEY_0", "GIT_CONFIG_VALUE_0"]) {
      if (saved[name] === undefined) delete process.env[name];
      else process.env[name] = saved[name];
    }
  };
}

async function rescueClone(repository: string, access: RescueAccess): Promise<RescueOutcome> {
  const directory = await mkdtemp(join(tmpdir(), "offing-rescue-"));
  try {
    const url = `${access.origin ?? "https://github.com"}/${repository}.git`;
    await execute("git", ["clone", "-q", "--depth=1", "--no-tags", url, directory]);
    return await rescueCheckout(directory, repository, access);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}

export interface RescueSelection {
  repositories?: readonly string[];
  include?: readonly string[];
  exclude?: readonly string[];
  includeForks?: boolean;
}

export interface OrganizationRescue {
  results: RescueOutcome[];
  failures: Array<{ repository: string; reason: string }>;
}

/** One pull request per repository of an organization. A repository that fails is reported and the rest continue. */
export async function rescueOrganization(
  namespace: string,
  access: RescueAccess,
  selection: RescueSelection = {},
): Promise<OrganizationRescue> {
  const host = githubFleetHost(access.token, access.apiUrl ? { api: `${access.apiUrl}/` } : {});
  const repositories = (await host.listRepositories(namespace))
    .filter((repo) => !repo.archived && !repo.disabled && repo.defaultBranch)
    .filter((repo) => selection.includeForks || !repo.fork)
    .filter((repo) => !selection.repositories || selection.repositories.includes(repo.name))
    .filter((repo) => !selection.include?.length || matches(repo.name, selection.include))
    .filter((repo) => !matches(repo.name, selection.exclude))
    .map((repo) => repo.name)
    .sort((a, b) => a.localeCompare(b, "en"));
  const results: RescueOutcome[] = [];
  const failures: OrganizationRescue["failures"] = [];
  const restore = authenticate(access.origin ?? "https://github.com", access.token);
  try {
    for (const repository of repositories) {
      try {
        results.push(await rescueClone(repository, access));
      } catch (error) {
        failures.push({ repository, reason: error instanceof Error ? error.message : String(error) });
      }
    }
  } finally {
    restore();
  }
  return { results, failures };
}

/** The lines a person reads for one repository: the pull request, then everything left for them to change. */
export function describeRescue({ repository, status, number, url, fixes, refusals }: RescueOutcome): string {
  const change = number === undefined ? "" : ` pull request ${url ?? `#${number}`} (${fixes} fixed)`;
  return [
    `${repository}: ${status}${change}`,
    ...refusals.map(({ path, line, reason }) => `  warning: ${path}${line ? `:${line}` : ""}: ${reason}`),
  ].join("\n");
}
