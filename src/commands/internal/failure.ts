// The one way a command fails: the message on stderr, and in JSON mode the error document on stdout.
import process from "node:process";

import { renderActionable } from "../../errors.js";
import { classifyError, DEFAULT_REASONS, type ErrorCode } from "../../offing-error.js";
import { EXIT_CODES, type CommandContext, type FailureClass } from "../types.js";

let activeFail: CommandContext["fail"] | undefined;

/** Remembers the context so the top-level catch can emit the same JSON error document as the command that threw. */
export function bindContext(ctx: CommandContext): void {
  activeFail = ctx.fail.bind(ctx);
}

/** Failure path for errors thrown outside a command handler. Uses the bound context when `main` has started. */
export function fail(kind: FailureClass, message: string, appendix = "", reason?: ErrorCode): number {
  if (activeFail) return activeFail(kind, message, appendix, reason);
  process.stderr.write(`${message}\n${appendix}`);
  return EXIT_CODES[kind];
}

export function createCommandContext(
  rawArgs: readonly string[],
  help: string,
  completionScript: CommandContext["completionScript"] = () => undefined,
): CommandContext {
  const args = rawArgs.filter((argument) => argument !== "--debug");
  const formatValue = args[args.indexOf("--format") + 1];
  const jsonErrors = args.includes("--json") || (args.includes("--format") && formatValue === "json");
  const ctx: CommandContext = {
    jsonErrors,
    debug: rawArgs.includes("--debug"),
    help,
    exitCodes: EXIT_CODES,
    completionScript,
    fail(kind, message, appendix = "", reason = DEFAULT_REASONS[kind]) {
      process.stderr.write(`${message}\n${appendix}`);
      if (jsonErrors && kind !== "policy") {
        const document = {
          schemaVersion: "offing.error.v1",
          error: { code: kind, reason, exitCode: EXIT_CODES[kind], message },
        };
        process.stdout.write(`${JSON.stringify(document, null, 2)}\n`);
      }
      return EXIT_CODES[kind];
    },
    failActionable(kind, actionable) {
      const rendered = renderActionable(actionable);
      return ctx.fail(kind, rendered.message, rendered.appendix);
    },
    failError(error, appendix = "") {
      const { code, kind } = classifyError(error);
      return this.fail(kind, error instanceof Error ? error.message : String(error), appendix, code);
    },
  };
  return ctx;
}
