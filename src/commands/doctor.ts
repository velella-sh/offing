import process from "node:process";
import { diagnoseEnvironment, renderDoctorText } from "../doctor.js";
import { t } from "../i18n.js";
import { readRunnerText } from "../test-runners/files.js";
import { afterGates, type Gated } from "./runtime.js";
import type { CliCommand, CommandContext } from "./types.js";

async function doctorCi(state: Gated, ctx: CommandContext): Promise<number> {
  const branch = state.optionValue("--ci-branch") ?? "main";
  const rules = state.optionValue("--ci-rules");
  if (
    state.json ||
    [branch, rules].some((value) => value?.startsWith("-")) ||
    (state.args.includes("--ci-rules") && !rules) ||
    (state.args.includes("--ci-branch") && state.optionValue("--ci-branch") === undefined)
  ) {
    return ctx.fail(
      "usage",
      t("Usage: {command}", { command: "offing doctor [path] --ci [--ci-rules <file>] [--ci-branch <branch>]" }),
    );
  }
  try {
    const source = rules ? await readRunnerText(rules, 1024 * 1024) : undefined;
    if (rules && source === undefined) return ctx.fail("usage", t("--ci-rules needs a readable JSON file."));
    const facts: unknown = source === undefined ? undefined : JSON.parse(source);
    const { inspectRequiredChecks, renderRequiredChecks } = await import("../required-check-readiness/render.js");
    const result = await inspectRequiredChecks(state.pathArgument, branch, facts);
    process.stdout.write(`${renderRequiredChecks(result)}\n`);
    return 0;
  } catch (error) {
    return ctx.fail("usage", error instanceof Error ? error.message : t("Could not inspect workflow checks."));
  }
}

export const command: CliCommand = {
  name: "doctor",
  flags: ["--system", "--tests", "--json", "--data-version", "--ci", "--ci-branch", "--ci-rules"],
  example: "offing doctor --system",
  usage: [
    "  offing doctor [path] [--system] [--tests] [--json]",
    "  offing doctor [path] --ci [--ci-branch <branch>] [--ci-rules <file>]",
  ],
  usageSlots: [62, 62.1],
  run(args, ctx) {
    return afterGates("doctor", args, ctx, async (state) => {
      if (state.args.includes("--ci")) return doctorCi(state, ctx);
      const result = await diagnoseEnvironment(state.pathArgument, {
        system: state.args.includes("--system"),
        tests: state.args.includes("--tests"),
      });
      process.stdout.write(`${state.json ? JSON.stringify(result, null, 2) : renderDoctorText(result)}\n`);
      return result.summary.failed > 0 ? ctx.exitCodes.policy : 0;
    });
  },
};
