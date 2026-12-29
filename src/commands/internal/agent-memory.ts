import process from "node:process";
import { parseArgs } from "node:util";
import { changeMemory, sessionReport, sessionSummary, sessionSvg, validSession } from "../../agent-memory/store.js";
import type { CommandContext } from "../types.js";

export async function runMemoryInit(args: string[], ctx: CommandContext): Promise<number> {
  try {
    const { values, positionals } = parseArgs({
      args,
      allowPositionals: true,
      options: {
        memory: { type: "string" },
        session: { type: "string" },
        "dry-run": { type: "boolean" },
        yes: { type: "boolean", short: "y" },
      },
    });
    const mode = values.memory;
    const root = positionals[0] ?? ".";
    if (positionals.length > 1) return ctx.fail("usage", "Agent memory takes one repository path.");
    if (mode === "preview" && validSession(values.session)) {
      process.stdout.write(`${sessionSummary(await sessionReport(root, values.session), true)}\n`);
      return 0;
    }
    if ((mode !== "enable" && mode !== "clear") || (!values.yes && !values["dry-run"]) || values.session) {
      return ctx.fail(
        "usage",
        "Use --memory enable|clear with --yes or --dry-run, or --memory preview --session <id>.",
      );
    }
    process.stdout.write(`${await changeMemory(root, mode, values["dry-run"] === true)}\n`);
    return 0;
  } catch (error) {
    return ctx.fail("usage", error instanceof Error ? error.message : "Could not manage local agent memory.");
  }
}

export async function runSessionUsage(args: string[], ctx: CommandContext): Promise<number> {
  try {
    const { values } = parseArgs({
      args,
      options: { session: { type: "string" }, format: { type: "string" }, json: { type: "boolean" } },
    });
    const format = values.format ?? (values.json ? "json" : "text");
    if (
      !validSession(values.session) ||
      !["json", "text", "markdown", "svg"].includes(format) ||
      (values.json && values.format)
    ) {
      return ctx.fail("usage", "Use offing usage --session <id> [--format text|markdown|json|svg].");
    }
    const report = await sessionReport(process.cwd(), values.session);
    const output =
      format === "json"
        ? JSON.stringify(report, null, 2)
        : format === "svg"
          ? sessionSvg(report)
          : sessionSummary(report, format === "markdown");
    process.stdout.write(`${output}\n`);
    return 0;
  } catch (error) {
    return ctx.fail("usage", error instanceof Error ? error.message : "Could not read local session evidence.");
  }
}
