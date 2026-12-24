// Commands that look their flags up by name never see a mistyped one, so it changed the result without a word.
// The commands not listed here parse their own arguments and already refuse an unknown option.

import { valueOptions } from "../runtime.js";
import type { CliCommand } from "../types.js";

/** scan, baseline, explain, context, and report-issue run one scan, so each takes every `scan` flag. */
const SCAN_PIPELINE = new Set(["scan", "baseline", "explain", "context", "report-issue"]);

const CHECKED = new Set([
  ...SCAN_PIPELINE,
  "capabilities",
  "check",
  "countdown",
  "data",
  "dependabot-config",
  "diff",
  "doctor",
  "forecast",
  "receipt",
  "renovate-preset",
  "rollup",
]);

/**
 * Flags the shared gates read for any command, the scan-only ones they refuse with their own message, and the
 * `--today` alias countdown reads beside `--as-of`.
 */
const SHARED = ["--", "--json", "--format", "--data-version", "--kube-version"];
const REFUSED_LATER = ["--demo", "--lookahead", "--fail-on-eol", "--fail-within", "--write-status", "--no-cache"];
const REFUSED_SELECTORS = ["--package", "--only", "--exclude"];
const ALIASES: ReadonlyMap<string, string> = new Map([["countdown", "--today"]]);

/** The command's completion flags and every flag its `--help` lines name. */
const documentedFlags = (command: CliCommand): string[] => [
  ...command.flags,
  ...(command.usage.join(" ").match(/--[a-z][a-z-]*/g) ?? []),
];

/** The first option in `args` that the command named `name` does not take. */
export function unknownFlag(
  name: string,
  args: readonly string[],
  commands: readonly CliCommand[],
): string | undefined {
  if (!CHECKED.has(name)) return undefined;
  const sources = SCAN_PIPELINE.has(name) ? [name, "scan"] : [name];
  const known = new Set([
    ...SHARED,
    ...REFUSED_LATER,
    ...REFUSED_SELECTORS,
    ...commands.filter((command) => sources.includes(command.name)).flatMap(documentedFlags),
    ALIASES.get(name),
  ]);
  return args.find((argument, index) => {
    if (!argument.startsWith("-") || argument === "-") return false;
    // A value such as `-5` belongs to its option, which reports it better.
    if (!argument.startsWith("--") && valueOptions.has(args[index - 1] ?? "")) return false;
    // Only forecast parses `--flag=value`; everywhere else that spelling was ignored.
    return !known.has(name === "forecast" ? argument.replace(/=.*/s, "") : argument);
  });
}
