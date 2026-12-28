import { readFile, stat } from "node:fs/promises";
import { resolve } from "node:path";

import type { Finding } from "./domain.js";
import { OffingError } from "./offing-error.js";

/** A run log or annotation list is untrusted: it is size-capped, only matched, and never evaluated. */
const MAXIMUM_BYTES = 20_000_000;
const MAXIMUM_LINE = 2_000;
const MAXIMUM_EVIDENCE = 300;

export interface RedCause {
  /** What the removal message says is gone. */
  subject: string;
  evidence: { file: string; position: string; text: string };
  /** Where the scanned checkout declares it; empty when no finding matches. */
  declaredAt: string[];
}

interface Removal {
  pattern: RegExp;
  subject: (match: RegExpExecArray) => string;
  /** The rule ids whose findings declare what was removed. */
  rule: (match: RegExpExecArray) => RegExp;
}

const slug = (value: string): string => value.toLowerCase().replaceAll(/[ .]/g, "-");

/** Messages GitHub prints when it fails a run over something removed. Deprecation warnings are not causes. */
const REMOVALS: readonly Removal[] = [
  {
    pattern: /deprecated version of `actions\/(upload-artifact|download-artifact|cache)(?:\/[\w-]+)?: (v[\d.]+)`/,
    subject: ([, name, version]) => `actions/${name} ${version}`,
    rule: ([, name]) => new RegExp(`^github-actions\\.${name}\\.(?!node)`),
  },
  {
    pattern: /The `(set-env|add-path)` command is disabled/,
    subject: ([, command]) => `the ${command} workflow command`,
    rule: ([, command]) => new RegExp(`^github-actions\\.workflow-command\\.${command}$`),
  },
  {
    pattern: /This is a scheduled (Ubuntu|Windows Server|macOS)[ -](\d+(?:\.\d+)?) brownout/i,
    subject: ([, system, version]) => `the ${system} ${version} runner`,
    rule: ([, system = "", version = ""]) =>
      new RegExp(`^github-actions\\.runner\\.${slug(system.split(" ")[0] ?? "")}-${slug(version)}(-|$)`),
  },
  {
    pattern: /The configuration '(macos-\d+(?:\.\d+)?)[\w-]*-default' is not supported/,
    subject: ([, label]) => `the ${label} runner`,
    rule: ([, label = ""]) => new RegExp(`^github-actions\\.runner\\.${slug(label)}(-|$)`),
  },
];

interface Message {
  position: string;
  text: string;
}

/** Failure annotations of the GitHub check-run annotations API, or undefined when `contents` is not that JSON. */
function annotationMessages(contents: string): Message[] | undefined {
  if (!contents.trimStart().startsWith("[")) return undefined;
  let list: unknown;
  try {
    list = JSON.parse(contents);
  } catch {
    return undefined;
  }
  if (!Array.isArray(list)) return undefined;
  return list.flatMap((item: unknown, index) => {
    const { annotation_level: level, message } = (item ?? {}) as { annotation_level?: unknown; message?: unknown };
    return level === "failure" && typeof message === "string"
      ? [{ position: `annotation ${index + 1}`, text: message }]
      : [];
  });
}

/** The error lines of a run log. A step's script is echoed in color, so a message quoted there is not evidence. */
function errorLines(contents: string): Message[] {
  return contents.split(/\r?\n/).flatMap((text, index) => {
    const error = text.includes("##[error]") || /(?:^|\s)::error[ :]/.test(text);
    return error && !text.includes("\u001b[36;1m") ? [{ position: `line ${index + 1}`, text }] : [];
  });
}

/** Printable evidence that a runner cannot read back as a workflow command. */
function quoted(text: string): string {
  return text
    .replaceAll(/\p{Cc}\[[\d;]*m/gu, "")
    .replaceAll(/\p{Cc}+/gu, " ")
    .replace(/##\[error\]/, "")
    .replaceAll("##[", "## [")
    .replaceAll("```", "")
    .trim()
    .slice(0, MAXIMUM_EVIDENCE);
}

/** The causes the given files prove, one per removed thing. No cause means "unknown", never "healthy". */
export function redCauses(
  files: readonly { file: string; contents: string }[],
  findings: readonly Finding[],
): RedCause[] {
  const causes = new Map<string, RedCause>();
  for (const { file, contents } of files) {
    for (const { position, text } of annotationMessages(contents) ?? errorLines(contents)) {
      for (const removal of REMOVALS) {
        const match = removal.pattern.exec(text.slice(0, MAXIMUM_LINE));
        if (!match) continue;
        const subject = removal.subject(match);
        if (causes.has(subject)) continue;
        const rule = removal.rule(match);
        const declaredAt = findings
          .filter(({ ruleId }) => rule.test(ruleId))
          .map(({ location }) => (location.line ? `${location.path}:${location.line}` : location.path));
        causes.set(subject, {
          subject,
          evidence: { file, position, text: quoted(text) },
          declaredAt: [...new Set(declaredAt)],
        });
      }
    }
  }
  return [...causes.values()];
}

export async function readRunEvidence(paths: readonly string[]): Promise<{ file: string; contents: string }[]> {
  return Promise.all(
    paths.map(async (file) => {
      const info = await stat(file).catch(() => undefined);
      if (!info?.isFile() || info.size > MAXIMUM_BYTES) {
        throw new OffingError(
          "invalid-argument",
          `The run log ${file} must be a readable file of at most ${MAXIMUM_BYTES / 1_000_000} MB.`,
        );
      }
      return { file, contents: await readFile(file, "utf8") };
    }),
  );
}

export function whyRedText(causes: readonly RedCause[]): string {
  if (causes.length === 0) return "Why red: unknown. No error in the given log shows that something reached its end.";
  return causes
    .map(({ subject, evidence, declaredAt }) =>
      [
        `Why red: end of life. GitHub removed ${subject}.`,
        `  Evidence: ${evidence.file} ${evidence.position}: ${evidence.text}`,
        `  Declared at: ${declaredAt.join(", ") || "no matching finding in this checkout"}`,
      ].join("\n"),
    )
    .join("\n");
}

/** Answers the Action's `why-red-log` in the run log and the job summary. The files are the workflow's own. */
export async function publishWhyRed(
  input: string | undefined,
  root: string,
  result: { findings: readonly Finding[] },
  writeSummary: (body: string) => Promise<void>,
): Promise<void> {
  const paths = (input ?? "").split(/\r?\n/).flatMap((line) => line.trim() || []);
  if (paths.length === 0) return;
  const files = await readRunEvidence(paths.map((path) => resolve(root, path)));
  const answer = whyRedText(redCauses(files, result.findings));
  console.log(answer);
  await writeSummary(`\n### Why is CI red?\n\n\`\`\`text\n${answer}\n\`\`\`\n`);
}
