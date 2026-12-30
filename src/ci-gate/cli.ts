import { resolve } from "node:path";
import { parseArgs } from "node:util";
import type { CommandContext } from "../commands/types.js";
import type { EventRefs } from "./context.js";
import { gitlabRefs } from "./gitlab.js";
import { failedCiGate, runCiGate, type GateOptions } from "./index.js";
import { baselineOptions, ciHistoryDepth, ciLifecycleRules, gateMode, gateThreshold } from "./options.js";
import { renderCiDecision, renderCiSummary, writeCiCodeQuality } from "./render.js";

const string = { type: "string" } as const;
const boolean = { type: "boolean" } as const;
const options = {
  ci: boolean,
  json: boolean,
  format: string,
  base: string,
  head: string,
  "ci-mode": string,
  "ci-provider": string,
  "ci-full": boolean,
  "ci-incremental": boolean,
  "ci-fetch-depth": string,
  "code-quality-report": string,
  "fail-on": string,
  "fail-on-eol": boolean,
  "fail-within": string,
  today: string,
  "as-of": string,
  "data-version": string,
  baseline: { ...string, multiple: true } as const,
  "baseline-warn-days": string,
  "on-expired": string,
};

export const ciOnlyFlags = [
  "--base",
  "--head",
  "--ci-mode",
  "--ci-provider",
  "--ci-full",
  "--ci-incremental",
  "--ci-fetch-depth",
  "--code-quality-report",
];

function providerEvent(provider: string | undefined): EventRefs {
  if (provider === "gitlab") return gitlabRefs(process.env);
  if (provider === undefined || provider === "generic") {
    return { provider: "generic", event: "explicit", base: undefined, head: undefined };
  }
  throw new Error("CI provider must be generic or gitlab.");
}

function parseCiCli(args: string[]) {
  const { values, positionals } = parseArgs({ args, options, allowPositionals: true });
  if (positionals.length > 1 || positionals[0] === "-") throw new Error("CI scan takes one local repository root.");
  if (values.format && values.format !== "json" && values.format !== "markdown") {
    throw new Error("CI scan supports json and markdown formats.");
  }
  if (values.json && values.format === "markdown") throw new Error("Choose one CI output format.");
  if (values.today && values["as-of"]) throw new Error("Choose either --today or --as-of.");
  return { values, root: resolve(positionals[0] ?? ".") };
}

export async function runCiCli(args: string[], ctx: CommandContext): Promise<number> {
  const { values, root } = parseCiCli(args);
  const event = providerEvent(values["ci-provider"]);
  const initial: GateOptions = { root, event, mode: "protect" };
  let result;
  try {
    result = await runCiGate({
      ...initial,
      mode: gateMode(values["ci-mode"]),
      threshold: gateThreshold(values["fail-on"]),
      base: values.base,
      head: values.head,
      fullScan: values["ci-full"],
      incremental: values["ci-incremental"],
      historyDepth: ciHistoryDepth(values["ci-fetch-depth"]),
      today: values.today ?? values["as-of"],
      dataVersion: values["data-version"] ?? process.env.OFFING_DATA_VERSION,
      baseline: values.baseline,
      baselineOptions: baselineOptions(values["baseline-warn-days"], values["on-expired"]),
      rules: ciLifecycleRules(values["fail-on-eol"] === true, values["fail-within"]),
    });
  } catch (error) {
    result = failedCiGate(initial, "invalid-ci-options", error instanceof Error ? error.message : undefined);
  }
  if (values["code-quality-report"]) await writeCiCodeQuality(values["code-quality-report"], result);
  const json = ctx.jsonErrors || values.json || values.format === "json";
  process.stdout.write(json ? renderCiDecision(result.decision) : renderCiSummary(result.decision));
  if (result.detail) process.stderr.write(`Offing CI: ${result.detail}\n`);
  return result.decision.exitCode;
}
