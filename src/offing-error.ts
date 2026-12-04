import { EbbError, type EbbErrorCode } from "@velella/ebb/errors";

/**
 * The one error model. Every failure a user can see carries a stable reason code, and the code decides the failure
 * class: the CLI maps the class to an exit code and the MCP server reports the same code on its error results.
 */

/** The failure classes and their exit codes. `policy` (1) and `usage` (2) keep the codes Offing has always used. */
export const EXIT_CODES = {
  policy: 1,
  usage: 2,
  data: 3,
  parse: 4,
  internal: 5,
} as const;
export type FailureClass = keyof typeof EXIT_CODES;

/** Every stable reason code and the class it belongs to. A code is never renamed or moved to another class. */
export const ERROR_CODES = {
  "policy-failed": "policy",
  "invalid-argument": "usage",
  "invalid-config": "usage",
  "invalid-data-version": "usage",
  "unknown-command": "usage",
  "scaffold-failed": "usage",
  "finding-not-found": "data",
  "finding-not-observed": "data",
  "data-unavailable": "data",
  "data-update-failed": "data",
  "package-file-not-found": "data",
  "invalid-purl": "parse",
  "invalid-version": "parse",
  "invalid-date": "parse",
  "invalid-agent-file": "parse",
  "invalid-sbom": "parse",
  "invalid-input": "parse",
  "scan-memory-exceeded": "internal",
  internal: "internal",
} as const satisfies Record<string, FailureClass>;
export type ErrorCode = keyof typeof ERROR_CODES;

/** The reason code a failure reports when its raiser names none: the least specific code of the class. */
export const DEFAULT_REASONS: Record<FailureClass, ErrorCode> = {
  policy: "policy-failed",
  usage: "invalid-argument",
  data: "data-unavailable",
  parse: "invalid-input",
  internal: "internal",
};

/** The failure class a reason code belongs to. */
export function failureClassOf(code: ErrorCode): FailureClass {
  return ERROR_CODES[code];
}

/** An error with a stable reason code. Domain errors extend it so no failure reaches a user without one. */
export class OffingError extends Error {
  readonly code: ErrorCode;

  constructor(code: ErrorCode, message: string) {
    super(message);
    this.name = "OffingError";
    this.code = code;
  }

  /** The failure class, and so the CLI exit code, this error maps to. */
  get kind(): FailureClass {
    return failureClassOf(this.code);
  }
}

const EBB_TO_OFFING_CODE = {
  "invalid-purl": "invalid-purl",
  "invalid-version": "invalid-version",
  "invalid-data-version": "invalid-data-version",
  "data-unavailable": "data-unavailable",
  "data-update-failed": "data-update-failed",
  "invalid-date": "invalid-date",
  "package-file-not-found": "package-file-not-found",
  internal: "internal",
  "rule-not-found": "data-unavailable",
  offline: "data-update-failed",
  "no-network": "data-update-failed",
  "dns-failure": "data-update-failed",
  "proxy-error": "data-update-failed",
  "rate-limited": "data-update-failed",
  "cache-read-only": "data-update-failed",
} as const satisfies Record<EbbErrorCode, ErrorCode>;

/**
 * The reason code and failure class of any thrown value, expressed in Offing's error vocabulary.
 */
export function classifyError(error: unknown): {
  code: ErrorCode;
  kind: FailureClass;
} {
  if (error instanceof OffingError) return { code: error.code, kind: error.kind };
  if (error instanceof EbbError) {
    const code = EBB_TO_OFFING_CODE[error.code];
    return { code, kind: failureClassOf(code) };
  }
  return { code: "internal", kind: "internal" };
}
