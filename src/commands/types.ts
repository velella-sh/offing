import type { OffingConfig } from "../config.js";
import type { ScanSelection } from "../domain.js";
import type { ActionableMessage } from "../errors.js";

import { EXIT_CODES, type ErrorCode, type FailureClass } from "../offing-error.js";

export { EXIT_CODES };
export type { FailureClass };

export interface Prepared {
  readonly command: string;
  readonly args: string[];
  readonly positional: string[];
  readonly findingId: string | undefined;
  readonly pathArgument: string;
  readonly demo: boolean;
  /** Shown as the report's root when `pathArgument` is a temporary copy of a remote repository. */
  readonly rootLabel?: string;
  readonly config: OffingConfig | undefined;
  readonly dataVersionFlag: string | undefined;
  readonly dataVersionIndex: number;
  readonly format: string | undefined;
  readonly formatIndex: number;
  optionValue(name: string): string | undefined;
  optionValues(name: string): string[];
}

export interface Gated extends Prepared {
  readonly json: boolean;
  readonly noCache: boolean;
  readonly selection: ScanSelection | undefined;
}

/** Shared helpers a command handler needs. Command files take this instead of importing the CLI entry. */
export interface CommandContext {
  readonly jsonErrors: boolean;
  readonly debug: boolean;
  /** Full `--help` text, for usage errors that append it. */
  readonly help: string;
  readonly exitCodes: typeof EXIT_CODES;
  /** The shell completion script for `shell`, or undefined when the shell is unknown. Supplied by the CLI entry. */
  completionScript(shell: string | undefined): string | undefined;
  fail(kind: FailureClass, message: string, appendix?: string, reason?: ErrorCode): number;
  /** Fails with the class and reason code carried by `error`; anything that is not an `OffingError` is `internal`. */
  failError(error: unknown, appendix?: string): number;
  failActionable(kind: FailureClass, actionable: ActionableMessage): number;
}

export interface CliCommand {
  readonly name: string;
  /** Flags offered by shell completions after the command name. */
  readonly flags: readonly string[];
  /** One runnable example line shown under Examples: in --help. */
  readonly example: string;
  /** Full usage lines for --help (exactly the current HELP lines for that command, including leading spaces / wording). */
  readonly usage: readonly string[];
  /**
   * Index of each `usage` line in the historical Usage block. Lines without a slot are appended, so a new command
   * does not need to edit this layout to show up in `--help`.
   */
  readonly usageSlots?: readonly number[];
  /** Optional completion extras (subcommands for data/watch/completions). */
  readonly completion?: {
    readonly subcommands?: readonly string[];
    readonly extraWords?: readonly string[];
  };
  run(args: string[], ctx: CommandContext): Promise<number>;
}
