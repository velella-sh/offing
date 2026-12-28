import { readFile } from "node:fs/promises";

import type { Baseline } from "../baseline.js";
import { record } from "../github-api-values.js";

/** The branch the onboarding app opens its pull request from. */
export const ONBOARDING_BRANCH = "offing/onboarding";

function onOnboardingBranch(env: Record<string, string | undefined>): boolean {
  return (
    env.GITHUB_HEAD_REF === ONBOARDING_BRANCH ||
    env.GITHUB_REF_NAME === ONBOARDING_BRANCH ||
    env.GITHUB_REF === `refs/heads/${ONBOARDING_BRANCH}`
  );
}

/**
 * True for the onboarding pull request this repository opens itself. A fork that names its branch
 * `offing/onboarding` is an ordinary pull request and must still meet the severity gate.
 */
export async function isOnboardingRun(env: Record<string, string | undefined>): Promise<boolean> {
  if (!onOnboardingBranch(env)) return false;
  const eventPath = env.GITHUB_EVENT_PATH;
  if (!eventPath) return true;
  let event: unknown;
  try {
    event = JSON.parse(await readFile(eventPath, "utf8"));
  } catch {
    return false;
  }
  const headRepository = record(record(record(record(event)?.pull_request)?.head)?.repo)?.full_name;
  return headRepository === undefined || headRepository === env.GITHUB_REPOSITORY;
}

/** The generated baseline as a suggested file the onboarding pull request can add. */
export function renderBaselineProposal(path: string, baseline: Baseline): string {
  const count = baseline.findings.length;
  return [
    `### Suggested file: \`${path}\``,
    "",
    `\`${path}\` does not exist yet, so this first run on \`${ONBOARDING_BRANCH}\` recorded today's ${count} finding${count === 1 ? "" : "s"} in this baseline. Add the file to this branch; later runs suppress these findings and report only new ones. Offing never writes to your repository.`,
    "",
    "```json",
    JSON.stringify(baseline, null, 2),
    "```",
    "",
  ].join("\n");
}
