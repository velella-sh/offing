import type { EvidenceSource, Severity } from "../domain.js";
import type { InputIssue } from "./discover.js";

export interface InstructionEvidence {
  path: string;
  section: string[];
  line: number;
  kind: "typed" | "runtime" | "package" | "historical" | "unknown";
  status: "finding" | "no-data" | "unknown" | "historical" | "error";
  reason?: string;
  ruleId?: string;
  title?: string;
  severity?: Severity;
  source?: EvidenceSource;
  replacement?: string;
}

export interface InstructionReport {
  schemaVersion: "offing.instruction-audit.v1";
  ebbDataVersion: string;
  files: { path: string; family: string }[];
  evidence: InstructionEvidence[];
  issues: InputIssue[];
}

function inline(value: string): string {
  const clean = Array.from(value, (character) => {
    const code = character.charCodeAt(0);
    return code < 32 || code === 127 ? " " : character;
  }).join("");
  return clean.replace(/[\\`*_{}[\]<>|]/g, "\\$&");
}

function evidenceLine(item: InstructionEvidence): string {
  const section = item.section.length ? " · " + item.section.map(inline).join(" / ") : "";
  const detail = item.title
    ? ` · ${inline(item.title)} (${item.severity ?? "info"})`
    : item.reason
      ? ` · ${item.reason}`
      : "";
  const source = item.source && /^https?:\/\/[^\s<>]+$/.test(item.source.url) ? ` · <${item.source.url}>` : "";
  const remediation = item.replacement ? ` · Replacement ${inline(item.replacement)}` : "";
  return `- ${inline(item.path)}:${item.line}${section} · ${item.kind} · ${item.status}${detail}${source}${remediation}`;
}

export function renderInstructionAudit(report: InstructionReport, json: boolean): string {
  if (json) return JSON.stringify(report, null, 2) + "\n";
  const findings = report.evidence.filter(({ status }) => status === "finding").length;
  return [
    "# Offing instruction audit",
    "",
    `${report.files.length} files, ${findings} findings · Ebb ${inline(report.ebbDataVersion)}`,
    "",
    ...report.evidence.map(evidenceLine),
    ...report.issues.map(({ path, reason }) => `- ${inline(path)} · ${reason}`),
    "",
  ].join("\n");
}
