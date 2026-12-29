import process from "node:process";
import { parseArgs } from "node:util";

import { renderUsageText, summarizeUsage, usageLogPath } from "../usage-log.js";
import type { CliCommand, CommandContext } from "./types.js";

const usage = ["  offing usage [--file <path>] [--json]", "  offing usage --session <id> [--format json|markdown|svg]"];
const usageText = `Usage:\n${usage.join("\n")}`;

function parse(args: string[]) {
  try {
    return parseArgs({
      args,
      options: {
        file: { type: "string" },
        json: { type: "boolean" },
        session: { type: "string" },
        format: { type: "string" },
      },
    }).values;
  } catch {
    return undefined;
  }
}

async function runSummary(file: string | undefined, json: boolean): Promise<number> {
  if (!file) {
    process.stdout.write(
      "Usage logging is off. Set OFFING_USAGE_LOG=1 (or a file path) to record dependency checks locally, then run `offing usage`. Nothing leaves this machine.\n",
    );
    return 0;
  }
  const summary = await summarizeUsage(file);
  process.stdout.write(`${json ? JSON.stringify(summary, null, 2) : renderUsageText(summary)}\n`);
  return 0;
}

async function runSession(sessionId: string, format: string, ctx: CommandContext): Promise<number> {
  const { isSessionId, renderSessionReport, sessionFormats, sessionReport } = await import(
    "../session-report/index.js"
  );
  const chosen = sessionFormats.find((candidate) => candidate === format);
  if (!chosen || !isSessionId(sessionId)) return ctx.fail("usage", usageText);
  const report = await sessionReport(process.cwd(), sessionId);
  if (!report)
    return ctx.fail(
      "usage",
      "Agent memory is off for this project. Run `offing init --agent-memory`; sessions recorded after that can be reported.",
    );
  process.stdout.write(`${renderSessionReport(report, chosen)}\n`);
  return 0;
}

/**
 * `usage`: summarizes the local check log, which exists only when `OFFING_USAGE_LOG` turned it on. With
 * `--session`, reports one agent session from the project's opt-in memory instead.
 */
export const command: CliCommand = {
  name: "usage",
  flags: ["--file", "--json", "--session", "--format"],
  example: "offing usage --json",
  usage,
  usageSlots: [40],
  async run(args, ctx) {
    const values = parse(args);
    if (!values) return ctx.fail("usage", usageText);
    const { file, json, session, format } = values;
    if (session !== undefined) {
      // `--json` is the short form of `--format json`; a log file has no sessions.
      if (file !== undefined || (json && format !== undefined)) return ctx.fail("usage", usageText);
      return runSession(session, json ? "json" : (format ?? "markdown"), ctx);
    }
    if (format !== undefined || file === "") return ctx.fail("usage", usageText);
    return runSummary(file ?? usageLogPath(), json ?? false);
  },
};
