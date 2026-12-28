// Forgejo and Gitea run GitHub-style workflows: the runner sets the GITHUB_* variables to its own server, and
// the comment endpoints match GitHub's. The commit status is the part a GitHub run does not post itself.

import { githubRequest, type PullRequestCommentTarget } from "./pr-comment.js";

export type Forge = "forgejo" | "gitea";

type Env = Record<string, string | undefined>;

export function detectForge(env: Env): Forge | undefined {
  // Forgejo's runner also sets GITEA_ACTIONS, so it is read first.
  if (env.FORGEJO_ACTIONS === "true") return "forgejo";
  return env.GITEA_ACTIONS === "true" ? "gitea" : undefined;
}

const origin = (url: string | undefined): string | undefined =>
  url && URL.canParse(url) ? new URL(url).origin : undefined;

/**
 * On Forgejo and Gitea the token may only reach the server that runs the job. Removes it, and returns false,
 * when the API URL is missing or points elsewhere, so no later step can fall back to api.github.com.
 */
export function keepTokenOnForge(env: Env): boolean {
  if (!detectForge(env)) return true;
  const api = origin(env.GITHUB_API_URL);
  if (api !== undefined && api === origin(env.GITHUB_SERVER_URL)) return true;
  delete env["INPUT_GITHUB-TOKEN"];
  console.log(
    "::warning title=Offing withheld the token::GITHUB_API_URL is not on the GITHUB_SERVER_URL origin, so no comment or status is sent.",
  );
  return false;
}

async function postCommitStatus(
  target: Pick<PullRequestCommentTarget, "apiUrl" | "repository" | "token">,
  sha: string,
  status: { state: "success" | "failure"; description: string; target_url?: string },
): Promise<void> {
  await githubRequest(
    target,
    "POST",
    `/repos/${target.repository}/statuses/${encodeURIComponent(sha)}`,
    { context: "offing", ...status },
    AbortSignal.timeout(10_000),
  );
}

/** Sets the "offing" commit status on Forgejo and Gitea. A status that cannot be posted warns, never fails. */
export async function postForgeStatus(
  env: Env,
  headSha: string | undefined,
  findings: number,
  failed: boolean,
  fork = false,
): Promise<void> {
  const { GITHUB_API_URL: apiUrl, GITHUB_REPOSITORY: repository, GITHUB_SERVER_URL: server } = env;
  const token = env["INPUT_GITHUB-TOKEN"];
  const sha = headSha ?? env.GITHUB_SHA;
  if (!detectForge(env) || !apiUrl || !repository || !token || !sha) return;
  if (fork) {
    console.log("::notice title=Offing commit status skipped::This fork pull request uses a read-only token.");
    return;
  }
  const run = env.GITHUB_RUN_NUMBER;
  try {
    await postCommitStatus({ apiUrl, repository, token }, sha, {
      state: failed ? "failure" : "success",
      description: `${findings} lifecycle finding${findings === 1 ? "" : "s"}, gate ${failed ? "failed" : "passed"}`,
      ...(server && run ? { target_url: `${server}/${repository}/actions/runs/${run}` } : {}),
    });
    console.log("Offing set its commit status.");
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    console.log(`::warning title=Offing could not set the commit status::${message.replace(/[\r\n%]/g, " ")}`);
  }
}
