import { LineCounter, isMap, isScalar, isSeq, parseDocument } from "yaml";
import type { Scalar, YAMLMap } from "yaml";

import { expandMatrix, resolveInput } from "./github-actions-matrix.js";
import type { InputScope } from "./github-actions-matrix.js";

/**
 * Reads the `dotnet-version` input of `actions/setup-dotnet` steps from one workflow file. The workflow is parsed,
 * never evaluated: an expression such as `${{ matrix.dotnet }}` is reported as one and left to the caller to leave
 * unclassified. Each entry carries the line of the version itself, so a multi-line value points at the right row.
 */

export interface SetupDotnetVersion {
  /** One version as written (`6.0.x`, `8.0.100`), or an expression. */
  value: string;
  line: number;
  expression: boolean;
  /** The matrix combinations that give this version. */
  combinations?: string[];
  /** The job the entry belongs to: every `setup-dotnet` step of one job installs SDKs side by side. */
  job?: string;
}

const SETUP_DOTNET = /^actions\/setup-dotnet@/i;

function entriesOf(node: Scalar, scope: InputScope): SetupDotnetVersion[] {
  if (typeof node.value !== "string" || !node.range) return [];
  // A block scalar (`|`) starts on the line after its header; any other scalar is on its own line.
  const block = node.type === "BLOCK_LITERAL";
  if (node.type === "BLOCK_FOLDED") {
    return [
      {
        value: node.value.trim(),
        line: scope.lines.linePos(node.range[0]).line,
        expression: true,
      },
    ];
  }
  return resolveInput(scope, node).flatMap(({ value: text, line, combinations }) =>
    text.split("\n").flatMap((raw, index) => {
      const value = raw.trim();
      if (value === "") return [];
      const entry = {
        value,
        line: block ? line + 1 + index : line,
        expression: value.includes("${{"),
      };
      return [combinations ? { ...entry, combinations } : entry];
    }),
  );
}

function stepVersions(step: unknown, scope: InputScope): SetupDotnetVersion[] {
  if (!isMap(step)) return [];
  const uses = step.get("uses");
  if (typeof uses !== "string" || !SETUP_DOTNET.test(uses)) return [];
  const inputs = step.get("with", true);
  if (!isMap(inputs)) return [];
  const version = inputs.get("dotnet-version", true);
  return version && isScalar(version)
    ? entriesOf(version, {
        ...scope,
        env: [step.get("env", true), ...scope.env],
      })
    : [];
}

function jobVersions(job: YAMLMap, scope: InputScope): SetupDotnetVersion[] {
  const steps = job.get("steps", true);
  if (!isSeq(steps)) return [];
  const matrix = expandMatrix(scope.document, job);
  const env = [job.get("env", true), ...scope.env];
  return steps.items.flatMap((step) => stepVersions(step, { ...scope, matrix, env }));
}

export function setupDotnetVersions(contents: string): SetupDotnetVersion[] {
  const lines = new LineCounter();
  const document = parseDocument(contents, {
    lineCounter: lines,
    prettyErrors: false,
  });
  if (document.errors.length > 0 || !isMap(document.contents)) return [];
  const jobs = document.contents.get("jobs", true);
  if (!isMap(jobs)) return [];
  const scope = { document, lines, env: [document.contents.get("env", true)] };
  return jobs.items.flatMap(({ key, value }) => {
    if (!isMap(value)) return [];
    const job = isScalar(key) ? String(key.value) : undefined;
    return jobVersions(value, scope).map((entry) => (job === undefined ? entry : { ...entry, job }));
  });
}

/** The release line a `dotnet-version` entry names, as the lowest and highest version it can stand for. */
export type DotnetVersionClass =
  { kind: "versions"; lowest: string; highest: string } | { kind: "unclassified"; reason: string };

const UNBOUNDED = 999_999;
const LITERAL = /^(\d+)(?:\.(\d+|x|\*))?(?:\.(\d+|x|\*|\dxx))?$/i;

export function classifyDotnetVersion(value: string): DotnetVersionClass {
  const match = LITERAL.exec(value);
  if (!match)
    return {
      kind: "unclassified",
      reason: `"${value}" is not a plain version, so Offing does not read it`,
    };
  const [, major, minor] = match;
  if (minor === undefined || /^[x*]$/i.test(minor)) {
    return {
      kind: "versions",
      lowest: `${major}.0.0`,
      highest: `${major}.${UNBOUNDED}.${UNBOUNDED}`,
    };
  }
  // 6.0.x, 6.0.4xx (an SDK band), 6.0.100, and 6.0 all name the 6.0 line.
  return {
    kind: "versions",
    lowest: `${major}.${minor}.0`,
    highest: `${major}.${minor}.${UNBOUNDED}`,
  };
}
