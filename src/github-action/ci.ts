import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { setOutput, writeSummary } from "../action-io.js";
import type { EventRefs } from "../ci-gate/context.js";
import { githubRefs } from "../ci-gate/github.js";
import { failedCiGate, runCiGate, type GateOptions, type GateResult } from "../ci-gate/index.js";
import { baselineOptions, ciHistoryDepth, ciLifecycleRules, gateMode, gateThreshold } from "../ci-gate/options.js";
import { renderCiDecision, renderCiSummary, writeCiReport } from "../ci-gate/render.js";

async function decide(input: GateOptions, env: NodeJS.ProcessEnv): Promise<GateResult> {
  try {
    const event: unknown = env.GITHUB_EVENT_PATH
      ? JSON.parse(await readFile(env.GITHUB_EVENT_PATH, "utf8"))
      : undefined;
    if (
      [env.INPUT_SBOM, env.INPUT_IMAGE, env.INPUT_PATHS, env["INPUT_RELEASE-GATE-DAYS"]].some((value) => value?.trim())
    ) {
      return failedCiGate(input, "incompatible-action-input");
    }
    return await runCiGate({
      ...input,
      event: githubRefs(env.GITHUB_EVENT_NAME, event),
      mode: gateMode(env["INPUT_CI-MODE"]),
      threshold: gateThreshold(env["INPUT_FAIL-ON-SEVERITY"]),
      fullScan: env["INPUT_CI-FULL"] === "true",
      historyDepth: ciHistoryDepth(env["INPUT_CI-FETCH-DEPTH"] || undefined),
      dataVersion: env.OFFING_DATA_VERSION,
      today: env.INPUT_TODAY,
      baseline: env.INPUT_BASELINE ? [env.INPUT_BASELINE] : undefined,
      baselineOptions: baselineOptions(env["INPUT_BASELINE-WARN-DAYS"], env["INPUT_ON-EXPIRED"]),
      rules: ciLifecycleRules(env["INPUT_FAIL-ON-EOL"] === "true", env["INPUT_FAIL-WITHIN"] || undefined),
    });
  } catch (error) {
    return failedCiGate(input, "invalid-action-input", error instanceof Error ? error.message : undefined);
  }
}

export async function runGitHubCiGate(env: NodeJS.ProcessEnv): Promise<void> {
  const workspace = env.GITHUB_WORKSPACE ?? process.cwd();
  const root = resolve(workspace, env.INPUT_PATH || ".");
  const event: EventRefs = { provider: "github", event: "unsupported", base: undefined, head: undefined };
  const result = await decide({ root, event, mode: "protect" }, env);
  const report = await writeCiReport(
    resolve(env.RUNNER_TEMP ?? workspace, "offing-ci-decision.json"),
    renderCiDecision(result.decision),
  );
  await setOutput("ci-decision-path", report);
  await writeSummary(renderCiSummary(result.decision));
  console.log(`Offing CI: ${result.decision.status} (${result.decision.reason})`);
  process.exitCode = result.decision.exitCode;
}
