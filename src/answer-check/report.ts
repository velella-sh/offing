import type { AnswerBlock, AnswerExtraction } from "./contracts.js";
import type { AnswerCheck } from "./scan.js";

export interface AnswerBlockReport {
  number: number;
  kind: AnswerBlock["kind"];
  line: number;
  contentLine: number;
  virtualPath?: string;
  checks: AnswerCheck[];
}

export interface AnswerReport {
  schemaVersion: "offing.answer-check.v1";
  ebbDataVersion: string;
  truncated?: AnswerExtraction["truncated"] | "check-limit";
  counts: { checked: number; withFindings: number; skipped: number; errors: number };
  blocks: AnswerBlockReport[];
}

function inline(value: string): string {
  return value.replace(/[\p{Cc}\p{Cf}]/gu, " ").replace(/[\\`*_{}[\]<>|]/g, "\\$&");
}

function renderCheck(check: AnswerCheck): string[] {
  return [
    `- Line ${check.line} · ${check.outcome}${check.reason ? ` · ${check.reason}` : ""}`,
    ...check.findings.map(({ line, ruleId, title, severity, sources, replacement, suggestedVersion, fixCommand }) => {
      const references = sources.flatMap(({ url }) => (/^https?:\/\/[^\s<>]+$/.test(url) ? [`<${url}>`] : []));
      const advice = [
        ...(replacement ? [`Replacement ${inline(replacement)}`] : []),
        ...(suggestedVersion ? [`Suggested version ${inline(suggestedVersion)}`] : []),
        ...(fixCommand ? [`Suggested command ${inline(fixCommand)}`] : []),
      ];
      const details = [`${inline(title)} (${severity}, ${inline(ruleId)})`, ...references, ...advice];
      return `  - Line ${line} · ${details.join(" · ")}`;
    }),
  ];
}

export function renderAnswerMarkdown(report: AnswerReport): string {
  const { checked, withFindings, skipped, errors } = report.counts;
  return [
    "# Offing answer check",
    "",
    `${checked} checked, ${withFindings} with findings, ${skipped} skipped, ${errors} with errors · Ebb ${inline(report.ebbDataVersion)}`,
    ...(report.truncated ? ["", `Input truncated · ${report.truncated}`] : []),
    ...report.blocks.flatMap(({ number, line, virtualPath, checks }) => [
      "",
      `## Block ${number} · Line ${line}${virtualPath ? ` · ${inline(virtualPath)}` : ""}`,
      "",
      ...checks.flatMap(renderCheck),
    ]),
  ].join("\n");
}
