import { appendFile, mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { githubRequest, reconcileAutopilotPullRequest } from "./action-fix-pr.js";
import type { AutopilotConfig } from "./autopilot/limits/config.js";
import { waveEcosystems } from "./autopilot/plan.js";
import { runReplayLoop } from "./autopilot/replay.js";
import { startRun, type AutopilotRun } from "./autopilot/state.js";
import { withAutopilotWorktree } from "./autopilot/worktree.js";
import { cooldownDays } from "./cooldown.js";
import { loadConfig } from "./config.js";
import { git } from "./fix/git.js";
import { autopilotEvidence, writeAutopilotArtifact } from "./github-action/autopilot-evidence.js";
import { recordAutopilotOutcome } from "./github-action/autopilot-tracking.js";
import {
  autopilotWorkspace,
  recordingFile,
  workflowBudget,
  workflowDriver,
  workflowWave,
} from "./github-action/autopilot-inputs.js";
import { openOffingBranches, windowRefusal } from "./pull-request-limits.js";

const actionSecrets = ["OFFING_ACTION_AUTOPILOT_KEY", "INPUT_GITHUB-TOKEN", "GITHUB_TOKEN", "GH_TOKEN"];
type Location = Awaited<ReturnType<typeof withAutopilotWorktree>>;
type PublicationTarget = Parameters<typeof reconcileAutopilotPullRequest>[0] & {
  /** Every pull request this job published, for the `autopilot-pr-urls` output. */
  urls: string[];
  /** Holds the proof directory of each run when the wave is split. */
  proofs?: string;
};

async function output(env: NodeJS.ProcessEnv, name: string, value: string) {
  if (env.GITHUB_OUTPUT) await appendFile(env.GITHUB_OUTPUT, `${name}=${value}\n`);
}

async function summary(env: NodeJS.ProcessEnv, message: string) {
  if (env.GITHUB_STEP_SUMMARY) await appendFile(env.GITHUB_STEP_SUMMARY, message + "\n");
}

function reportBudget(run: AutopilotRun, budget: AutopilotConfig["budget"] | undefined): string {
  const used = run.replay?.usage ?? { turns: 0, tokens: 0, costCents: 0 };
  const elapsed = run.replay?.elapsedMs ?? 0;
  const usage = `${elapsed} ms, ${used.turns} turns, ${used.tokens} tokens, ${used.costCents} cost cents`;
  const caps = budget?.run;
  const limit = caps
    ? `${caps.wallTimeMs} ms, ${caps.turns} turns, ${caps.tokens} tokens, ${caps.costCents} cost cents`
    : "unavailable";
  return [
    "### Offing Autopilot",
    "",
    `- Result — ${run.stopReason ?? run.state}`,
    `- Tests — ${run.replay?.tests ?? "not run"}`,
    `- Budget used — ${usage}`,
    `- Run limit — ${limit}`,
  ].join("\n");
}

function publicationTarget(
  env: NodeJS.ProcessEnv,
  workspace: Awaited<ReturnType<typeof autopilotWorkspace>>,
  wave: number,
): Omit<PublicationTarget, "base"> | undefined {
  if (env.INPUT_AUTOPILOT !== "true") return undefined;
  const token = env["INPUT_GITHUB-TOKEN"];
  const repository = env.GITHUB_REPOSITORY;
  if (!token || !repository || !/^[\w.-]+\/[\w.-]+$/u.test(repository))
    throw new Error("Offing Autopilot needs a GitHub token and GITHUB_REPOSITORY to publish wave results.");
  return {
    root: workspace.root,
    baseBranch: workspace.branch,
    repository,
    token,
    wave,
    urls: [],
    apiUrl: env.GITHUB_API_URL ?? "https://api.github.com",
    ...(env.GITHUB_GRAPHQL_URL ? { graphqlUrl: env.GITHUB_GRAPHQL_URL } : {}),
  };
}

async function publishWave(
  env: NodeJS.ProcessEnv,
  target: PublicationTarget,
  run: AutopilotRun,
  location: Location,
  evidence: ReturnType<typeof autopilotEvidence>,
) {
  const head = run.replay?.head;
  if (!head || run.replay?.tests === "unavailable") return;
  const changed = await git(location.tree, ["rev-parse", `${target.base}^{tree}`, `${head}^{tree}`]).then(
    (trees) => new Set(trees.trim().split(/\r?\n/u)).size === 2,
  );
  if (!changed) {
    if (run.state === "done") await reportPublication(env, target, await reconcileAutopilotPullRequest(target));
    return;
  }
  const proof = await evidence.publish(location.tree, location.directory, run);
  const directory = await writeAutopilotArtifact(proof.files, target.proofs ?? env.RUNNER_TEMP);
  await output(env, "autopilot-artifact-path", target.proofs ?? directory);
  const draft = run.state !== "done";
  if (draft && env["INPUT_AUTOPILOT-OPEN-RED"] !== "true") {
    await summary(env, "- Red wave skipped. Set autopilot-open-red to true to publish a draft.");
    return;
  }
  const url = runUrl(env, target.repository);
  const verify = `\nVerify from outside: download the run artifact, check out \`${head}\` and run \`offing verify offing-proof.json --repo .\`.\n`;
  const link = url ? `\n[Workflow proof and test logs](${url}#artifacts)\n` : "";
  const details = draft ? `\nStopped — ${run.stopReason ?? "verification incomplete"}.\n` : "";
  const days = await cooldownDays(location.tree);
  const why =
    days === 0
      ? ""
      : `\nCooldown: ${days} days, applied to the deterministic fixers. Versions the agent wrote were not checked.\n`;
  const proposal = { head, draft, body: proof.body + why + details + link + verify };
  await reportPublication(env, target, await reconcileAutopilotPullRequest(target, proposal));
}

function runUrl(env: NodeJS.ProcessEnv, repository: string): string | undefined {
  return env.GITHUB_SERVER_URL && env.GITHUB_RUN_ID
    ? `${env.GITHUB_SERVER_URL}/${repository}/actions/runs/${env.GITHUB_RUN_ID}`
    : undefined;
}

/** A tracking issue that cannot be written warns and leaves the run's own result in place. */
async function trackOutcome(
  env: NodeJS.ProcessEnv,
  target: Omit<PublicationTarget, "base">,
  run: AutopilotRun,
  report: string,
) {
  const url = runUrl(env, target.repository);
  const key = target.ecosystem === undefined ? target.wave : `${target.wave}-${target.ecosystem}`;
  const stopped = run.state === "done" ? undefined : report + (url ? `\n\n[Workflow run](${url})` : "");
  try {
    const number = await recordAutopilotOutcome(target, key, stopped);
    if (number !== undefined)
      await summary(env, `- Tracking issue — ${stopped === undefined ? "closed" : "recorded"} #${number}`);
  } catch {
    console.log("::warning title=Offing Autopilot tracking issue::The job needs the issues: write permission.");
  }
}

async function reportPublication(
  env: NodeJS.ProcessEnv,
  target: Pick<PublicationTarget, "urls">,
  result: Awaited<ReturnType<typeof reconcileAutopilotPullRequest>>,
) {
  if (result.url) target.urls.push(result.url);
  await output(env, "autopilot-pr-urls", JSON.stringify(target.urls));
  const detail = result.number === undefined ? (result.reason ? `: ${result.reason}` : "") : ` #${result.number}`;
  await summary(env, `- Pull request — ${result.status}${detail}`);
}

async function publishRun(
  env: NodeJS.ProcessEnv,
  target: Omit<PublicationTarget, "base"> | undefined,
  run: AutopilotRun,
  location: Location,
  evidence: ReturnType<typeof autopilotEvidence>,
) {
  if (!target) return;
  await output(env, "autopilot-pr-urls", JSON.stringify(target.urls));
  const base = run.checkout?.baseCommit;
  if (base) await publishWave(env, { ...target, base }, run, location, evidence);
}

function requireVerifiedRun(run: AutopilotRun, branch: string) {
  if (run.stopReason === "install-pinned-claude-code")
    throw new Error(
      "Install the pinned Claude Code version from the Agent drivers guide before running Offing Autopilot.",
    );
  if (run.state !== "done") throw new Error(`Offing Autopilot stopped (${run.stopReason ?? "unknown"}).`);
  console.log(`Offing Autopilot verified in ${branch}.`);
}

/** With `groupBy: "ecosystem"`, closes the open wave pull requests no run of this wave replaces. */
async function closeReplacedWaves(
  env: NodeJS.ProcessEnv,
  target: Omit<PublicationTarget, "base">,
  root: string,
  split: readonly string[],
) {
  const limits = (await loadConfig(root))?.pullRequests;
  const combined = `offing/autopilot/${target.wave}`;
  const open = await openOffingBranches(target.repository, (path) => githubRequest(target, "GET", path));
  const base = (await git(root, ["rev-parse", "HEAD"])).trim();
  for (const branch of open) {
    const ecosystem = branch.startsWith(`${combined}-`) ? branch.slice(combined.length + 1) : undefined;
    if (ecosystem === undefined && branch !== combined) continue;
    if (ecosystem !== undefined && split.includes(ecosystem)) continue;
    // The combined pull request stays while no replacement may be opened.
    if (ecosystem === undefined && windowRefusal(limits?.window, new Date())) continue;
    const stale = { ...target, base, ...(ecosystem === undefined ? {} : { ecosystem }) };
    await reportPublication(env, stale, await reconcileAutopilotPullRequest(stale));
  }
}

/** The ecosystems the wave is split into; `[undefined]` is one run over the whole wave. */
async function waveSplit(
  env: NodeJS.ProcessEnv,
  target: Omit<PublicationTarget, "base"> | undefined,
  root: string,
  wave: number,
): Promise<(string | undefined)[]> {
  if (!target || (await loadConfig(root))?.pullRequests?.groupBy !== "ecosystem") return [undefined];
  const split = await waveEcosystems(root, wave);
  if (split.length === 0) return [undefined];
  await closeReplacedWaves(env, target, root, split);
  target.proofs = await mkdtemp(join(env.RUNNER_TEMP || tmpdir(), "offing-action-proofs-"));
  return split;
}

export async function runActionAutopilot(
  env: NodeJS.ProcessEnv,
  runTests?: Parameters<typeof runReplayLoop>[4],
  createReplay?: Parameters<typeof runReplayLoop>[3]["createReplay"],
): Promise<boolean> {
  const key = env.OFFING_ACTION_AUTOPILOT_KEY;
  delete env.OFFING_ACTION_AUTOPILOT_KEY;
  if ((env.INPUT_AUTOPILOT ?? env.OFFING_ACTION_AUTOPILOT) !== "true") return false;
  const workspace = await autopilotWorkspace(env);
  const driver = workflowDriver(env, key);
  const wave = workflowWave(env);
  const target = publicationTarget(env, workspace, wave);
  const runBudget = workflowBudget(env);
  const context = { env, key, root: workspace.root, driver, wave, runBudget, runTests, createReplay };
  const runs: Awaited<ReturnType<typeof runWave>>[] = [];
  for (const ecosystem of await waveSplit(env, target, workspace.root, wave))
    runs.push(await runWave(context, target && ecosystem !== undefined ? { ...target, ecosystem } : target, ecosystem));
  for (const { run, branch } of runs) requireVerifiedRun(run, branch);
  return true;
}

interface WaveContext {
  env: NodeJS.ProcessEnv;
  key: string | undefined;
  root: string;
  driver: ReturnType<typeof workflowDriver>;
  wave: number;
  runBudget: ReturnType<typeof workflowBudget>;
  runTests: Parameters<typeof runReplayLoop>[4];
  createReplay: Parameters<typeof runReplayLoop>[3]["createReplay"];
}

/** One isolated run of the wave, or of its share for one ecosystem, and its publication. */
async function runWave(context: WaveContext, share: Omit<PublicationTarget, "base"> | undefined, ecosystem?: string) {
  const { env, key, root, driver, wave, runBudget, runTests, createReplay } = context;
  const evidence = autopilotEvidence({ ...env, OFFING_ACTION_AUTOPILOT_KEY: key }, actionSecrets);
  const run = startRun("prepare");
  const start = performance.now();
  let budget: AutopilotConfig["budget"] | undefined;
  const location = await withAutopilotWorktree(root, run, async (tree, checkout) => {
    if (env.GITHUB_SHA && env.GITHUB_SHA !== run.checkout?.baseCommit)
      throw new Error("Offing Autopilot requires the checkout to match GITHUB_SHA.");
    await runReplayLoop(
      tree,
      checkout,
      run,
      {
        file: driver.recording ? await recordingFile(tree, driver.recording) : "",
        selection: { wave, allowEmptyWave: true, ...(ecosystem === undefined ? {} : { ecosystem }) },
        allowedBaseline: new Set(),
        started: start,
        ...(driver.claude ? { claude: driver.claude } : {}),
        ...(createReplay ? { createReplay } : {}),
        runBudget,
        ...(share ? { capture: evidence.capture, secretEnv: actionSecrets } : {}),
        configure(config) {
          evidence.configure(config.secretEnv);
          budget = config.budget;
        },
      },
      runTests,
    );
  });
  const report = reportBudget(run, budget);
  await summary(env, report);
  if (share) await trackOutcome(env, share, run, report);
  await publishRun(env, share, run, location, evidence);
  return { run, branch: location.branch };
}
