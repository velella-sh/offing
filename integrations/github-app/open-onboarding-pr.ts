// Opens one onboarding pull request for a repository selected during app install.
// Skips when `.github/workflows/offing.yml` is already present. Stateless: temp dir is removed.

import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { CommitResult } from "./commit-files.ts";
import { commitFilesAndOpenPullRequest } from "./commit-files.ts";
import type { GitHubClient } from "./github-api.ts";
import { CI_WORKFLOW_FILE, CONFIG_FILE_NAME, ONBOARDING_BADGE_FILE, proposeOnboarding } from "./dist-modules.ts";
import { materializeRepository } from "./materialize.ts";
import { onboardingPullRequestBody } from "./pr-body.ts";

export type OnboardingResult =
  | { status: "skipped"; reason: string; repository: string }
  | (CommitResult & { repository: string; files: string[]; stacks: string[] });

export async function openOnboardingPullRequest(input: {
  owner: string;
  repo: string;
  github: GitHubClient;
  propose?: typeof proposeOnboarding;
}): Promise<OnboardingResult> {
  const fullName = `${input.owner}/${input.repo}`;
  const propose = input.propose ?? proposeOnboarding;
  const existing = await input.github.getFileText(input.owner, input.repo, CI_WORKFLOW_FILE);
  if (existing !== undefined) {
    return { status: "skipped", reason: "already-onboarded", repository: fullName };
  }

  const repository = await input.github.getRepository(input.owner, input.repo);
  const baseBranch = (repository as { default_branch: string } | undefined)?.default_branch ?? "";
  const root = await mkdtemp(join(tmpdir(), "offing-onboard-"));
  try {
    await materializeRepository({
      root,
      getFile: (path: string) => input.github.getFileText(input.owner, input.repo, path, baseBranch),
    });
    const proposal = await propose({ root, repository: fullName });
    const files = await filesForCommit(root, proposal.files);
    const body = onboardingPullRequestBody({
      repository: fullName,
      stacks: proposal.stacks,
      files: Object.keys(files).sort(),
    });
    const result = await commitFilesAndOpenPullRequest({
      github: input.github,
      owner: input.owner,
      repo: input.repo,
      baseBranch,
      body,
      files,
    });
    return { ...result, repository: fullName, files: Object.keys(files).sort(), stacks: proposal.stacks };
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

/** Turns the proposal map into commit paths; merges the badge into README.md. */
async function filesForCommit(root: string, proposalFiles: Record<string, string>): Promise<Record<string, string>> {
  const files: Record<string, string> = { ...proposalFiles };
  const badge = files[ONBOARDING_BADGE_FILE];
  delete files[ONBOARDING_BADGE_FILE];
  if (typeof badge === "string" && badge.length > 0) {
    files["README.md"] = await mergeBadge(root, badge);
  }
  // Keep workflow and config even if somehow missing from the proposal.
  if (files[CI_WORKFLOW_FILE] === undefined || files[CONFIG_FILE_NAME] === undefined) {
    throw new Error("onboarding proposal missing workflow or config");
  }
  return files;
}

async function mergeBadge(root: string, snippet: string): Promise<string> {
  const current = await readFile(join(root, "README.md"), "utf8").catch(() =>
    readFile(join(root, "readme.md"), "utf8").catch(() => ""),
  );
  if (current.includes(snippet.trim())) return current.endsWith("\n") ? current : `${current}\n`;
  if (current.length === 0) return `${snippet.trim()}\n`;
  return `${current.replace(/\s*$/, "")}\n\n${snippet.trim()}\n`;
}
