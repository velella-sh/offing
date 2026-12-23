import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import { builtInDetectors } from "./detectors/index.js";
import type { EvidenceSource, Finding } from "./domain.js";
import { scanRepository } from "./engine/index.js";
import { withFixHints, type FixHint } from "./fix-hint.js";
import { OffingError } from "./offing-error.js";
import { sortFindings } from "./engine/resolve.js";
import { required } from "./required.js";
import type { SnippetProjectFile } from "./snippet-runtime.js";
import { snippetSymbolFindings } from "./snippet-symbols.js";

export const CHECK_SNIPPET_SCHEMA_VERSION = "offing.check-snippet.v1" as const;

/** The longest repository-relative path a snippet may claim. */
export const MAX_SNIPPET_PATH_LENGTH = 256;
/** The largest snippet content, in bytes, that a single check accepts. */
export const MAX_SNIPPET_CONTENT_BYTES = 1_000_000;

/** The message a clean snippet carries, so a caller can show why nothing was flagged. */
export const NO_FINDINGS_MESSAGE = "No lifecycle findings in this snippet. Offing only checks what its rules cover.";

export type SnippetFinding = Omit<Finding, "replacement"> &
  FixHint & {
    code: string;
    replacement: string | null;
    source: EvidenceSource;
  };

export type SnippetInput = { path: string; content: string; project?: SnippetProjectFile };

export interface SnippetCheck {
  schemaVersion: typeof CHECK_SNIPPET_SCHEMA_VERSION;
  /** The repository-relative path the snippet was checked as. */
  path: string;
  /** Lifecycle findings with snippet-relative locations and replacement guidance. */
  findings: SnippetFinding[];
  /** One sentence a person or an agent can show as is. */
  message: string;
}

export class SnippetInputError extends OffingError {
  constructor(message: string) {
    super("invalid-argument", message);
    this.name = "SnippetInputError";
  }
}

/** Why the snippet input cannot be checked, or undefined when it is well-formed. */
export function snippetInputProblem(path: string, content: string): string | undefined {
  if (path.length === 0) return "path must be a non-empty repository-relative path.";
  if (path.startsWith("/") || path.startsWith("\\") || /^[A-Za-z]:[\\/]/.test(path)) {
    return `path must be relative to the repository root, not absolute: ${path}`;
  }
  if (path.split(/[\\/]/).includes("..")) {
    return `path must stay inside the repository: ${path}`;
  }
  if (path.length > MAX_SNIPPET_PATH_LENGTH) {
    return `path is longer than ${MAX_SNIPPET_PATH_LENGTH} characters.`;
  }
  if (Buffer.byteLength(content, "utf8") > MAX_SNIPPET_CONTENT_BYTES) {
    return `content is larger than ${MAX_SNIPPET_CONTENT_BYTES} bytes.`;
  }
  return undefined;
}

function describeFindings(findings: readonly Finding[], content: string): SnippetFinding[] {
  const lines = content.split(/\r?\n/);
  return sortFindings(findings).map((finding) => ({
    ...finding,
    code: (lines[(finding.location.line ?? 1) - 1] ?? "").trim().slice(0, 240),
    replacement: finding.replacement ?? null,
    source: required(finding.sources[0], "finding evidence"),
  }));
}

/**
 * Checks one file snippet in isolation: the content is written as the only file of a temporary
 * directory, at the intended repository-relative path, and every built-in detector reads it there.
 * The caller may supply one project file separately as evidence. This function never reads or writes
 * the real repository and removes its temporary directory even when the scan throws.
 */
export async function checkSnippet(
  input: SnippetInput,
  options: { scan?: typeof scanRepository } = {},
): Promise<SnippetCheck> {
  const { path, content, project } = input;
  const problem = snippetInputProblem(path, content);
  if (problem) throw new SnippetInputError(problem);
  if (project) {
    const projectProblem = snippetInputProblem(project.path, project.content);
    if (projectProblem) throw new SnippetInputError(`Invalid project file: ${projectProblem}`);
  }

  const scan = options.scan ?? scanRepository;
  const directory = await mkdtemp(join(tmpdir(), "offing-snippet-"));
  try {
    await mkdir(dirname(join(directory, path)), { recursive: true });
    await writeFile(join(directory, path), content, "utf8");
    const result = await scan(directory, builtInDetectors);
    const symbols = options.scan ? [] : await snippetSymbolFindings(path, content, undefined, project);
    const findings = await withFixHints(describeFindings([...result.findings, ...symbols], content));
    return {
      schemaVersion: CHECK_SNIPPET_SCHEMA_VERSION,
      path,
      findings,
      message:
        findings.length === 0
          ? NO_FINDINGS_MESSAGE
          : `${findings.length} lifecycle finding${findings.length === 1 ? "" : "s"} in this snippet.`,
    };
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}
