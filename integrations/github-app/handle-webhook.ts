// Installation webhook handler: verify signature, then open one onboarding PR per selected repo.

import { createAppJwt } from "./app-jwt.ts";
import {
  assertRepoName,
  createGitHubClient,
  createInstallationToken,
  parseInstallationId,
} from "./github-api.ts";
import type { OnboardingResult } from "./open-onboarding-pr.ts";
import { openOnboardingPullRequest } from "./open-onboarding-pr.ts";
import { verifySignature } from "./verify-signature.ts";

export class WebhookUnauthorizedError extends Error {
  constructor() {
    super("invalid webhook signature");
    this.name = "WebhookUnauthorizedError";
  }
}

export interface RepoRef {
  owner: string;
  repo: string;
}

export type WebhookResult = OnboardingResult | { status: "failed"; repository: string; reason: string };

/** Repositories named by an `installation` or `installation_repositories` payload. */
export function repositoriesFromPayload(eventName: string, payload: Record<string, unknown>): RepoRef[] {
  if (eventName === "installation" && payload.action === "created") {
    return normalizeRepos(payload.repositories);
  }
  if (eventName === "installation_repositories" && payload.action === "added") {
    return normalizeRepos(payload.repositories_added);
  }
  return [];
}

function normalizeRepos(list: unknown): RepoRef[] {
  if (!Array.isArray(list)) return [];
  const out: RepoRef[] = [];
  for (const entry of list as Array<{ full_name?: unknown } | null>) {
    const fullName = entry?.full_name;
    if (typeof fullName !== "string" || !fullName.includes("/")) continue;
    const [owner, repo] = fullName.split("/");
    try {
      out.push({ owner: assertRepoName(owner, "owner"), repo: assertRepoName(repo, "repo") });
    } catch {
      // Skip malformed names so a bad entry cannot reshape API paths.
    }
  }
  return out;
}

export async function handleWebhook(input: {
  rawBody: string;
  signature: string | undefined;
  eventName: string;
  secret: string;
  appId: string | number;
  privateKeyPem: string;
  fetchImpl?: typeof fetch;
  openPullRequest?: typeof openOnboardingPullRequest;
}): Promise<{ results: WebhookResult[] }> {
  if (!verifySignature(input.secret, input.signature ?? "", input.rawBody)) {
    throw new WebhookUnauthorizedError();
  }
  const payload = JSON.parse(input.rawBody) as Record<string, unknown> & { installation?: { id?: unknown } };
  const repos = repositoriesFromPayload(input.eventName, payload);
  if (repos.length === 0) return { results: [] };

  const installationId = parseInstallationId(payload.installation?.id);
  const jwt = createAppJwt({ appId: input.appId, privateKeyPem: input.privateKeyPem });
  const token = await createInstallationToken({
    jwt,
    installationId,
    ...(input.fetchImpl === undefined ? {} : { fetchImpl: input.fetchImpl }),
  });
  const github = createGitHubClient({
    token,
    ...(input.fetchImpl === undefined ? {} : { fetchImpl: input.fetchImpl }),
  });
  const open = input.openPullRequest ?? openOnboardingPullRequest;
  const results: WebhookResult[] = [];
  for (const { owner, repo } of repos) {
    const repository = `${owner}/${repo}`;
    try {
      results.push(await open({ owner, repo, github }));
    } catch (error) {
      const reason = error instanceof Error ? error.message : String(error);
      results.push({ status: "failed", repository, reason });
    }
  }
  return { results };
}
