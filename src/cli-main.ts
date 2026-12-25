import { environmentLanguage, isTranslatable, LANGUAGES, setLanguage, t, takeLanguageFlag } from "./i18n.js";
import process from "node:process";

import { cliOptionArgs } from "./cli-args.js";
import { commands } from "./commands/index.generated.js";
import { unknownFlag } from "./commands/internal/unknown-flags.js";
import { bindContext, createCommandContext, fail } from "./commands/runtime.js";
import { isCompletionShell, renderCompletions, renderHelp, renderShortHelp } from "./completions.js";
import { unexpectedFailure } from "./errors.js";
import { classifyError } from "./offing-error.js";
import { runOnboarding } from "./onboarding/first-run.js";
import { VERSION } from "./version.js";

function selectLanguage(args: readonly string[], flag: string | undefined): void {
  const name = args.find((argument) => argument !== "--debug");
  const known = commands.some((command) => command.name === name);
  setLanguage(isTranslatable(args, known) ? (flag ?? environmentLanguage(process.env)) : "en");
}

/** Dispatches one CLI invocation and returns its exit code. Exported so tests can drive the shipping commands in process. */
export async function main(input: readonly string[]): Promise<number> {
  const { args: rawArgs, flag } = takeLanguageFlag(input, cliOptionArgs(input).length);
  const optionArgs = cliOptionArgs(rawArgs);
  selectLanguage(optionArgs, flag);
  const help = renderHelp(commands);
  const ctx = createCommandContext(optionArgs, help, (shell) =>
    isCompletionShell(shell) ? renderCompletions(shell) : undefined,
  );
  bindContext(ctx);
  const args = optionArgs.filter((argument) => argument !== "--debug");
  if (args.includes("--help") || args.includes("-h")) {
    const full = args.includes("--all") || commands.some((command) => command.name === args[0]);
    process.stdout.write(full ? help : renderShortHelp());
    return 0;
  }
  if (args.includes("--version") || args.includes("-v")) {
    process.stdout.write(`${VERSION}\n`);
    return 0;
  }
  const name = args[0];
  if (flag !== undefined && !LANGUAGES.includes(flag)) {
    const expected = LANGUAGES.join(", ");
    return ctx.fail(
      "usage",
      t("Unknown language for --lang: {value} (expected {list}).", { value: flag, list: expected }),
    );
  }
  if (name === undefined || name === "--as-of" || name === "--json") return runOnboarding(args, ctx);
  const command = commands.find((candidate) => candidate.name === name);
  if (!command)
    return ctx.fail("usage", t("Unknown command: {name}", { name }), `\n${renderShortHelp()}`, "unknown-command");
  const unknown = unknownFlag(name, args.slice(1), commands);
  if (unknown !== undefined) return ctx.fail("usage", `Unknown option: ${unknown}. Run offing --help.`);
  return command.run([...args.slice(1), ...rawArgs.slice(optionArgs.length)], ctx);
}

/**
 * The process entry: runs one command and renders an unexpected failure the same way for every caller.
 * Returns the exit code, which the executable assigns to `process.exitCode`.
 */
export async function run(rawArgs: readonly string[] = process.argv.slice(2)): Promise<number> {
  try {
    return await main(rawArgs);
  } catch (error) {
    return reportCliFailure(error, rawArgs);
  }
}

export function reportCliFailure(error: unknown, rawArgs: readonly string[]): number {
  const { code, kind } = classifyError(error);
  // Only Offing and Ebb errors classify as anything but internal, and both are Errors.
  if (kind !== "internal" && error instanceof Error) return fail(kind, error.message, "", code);
  const { message, appendix } = unexpectedFailure(error, cliOptionArgs(rawArgs).includes("--debug"));
  return fail("internal", message, appendix, code);
}
