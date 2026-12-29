import { realpath } from "node:fs/promises";
import { join } from "node:path";
import { SECTION_BEGIN, SECTION_END } from "../agent-instructions.js";
import { extractAnswer } from "../answer-check/extract.js";
import { createDependencyChecker } from "../check-dependency.js";
import { checkSnippet } from "../check-snippet.js";
import { bundledRules, getActiveData } from "../ebb-data.js";
import { readRunnerText } from "../test-runners/files.js";
import { classifyInstruction, type Instruction } from "./classify.js";
import { discoverInstructions, type InputIssue } from "./discover.js";
import type { InstructionEvidence, InstructionReport } from "./report.js";

type Checker = ReturnType<typeof createDependencyChecker>;
const maxInputs = 300;

function maskManaged(content: string): string {
  let managed = false;
  return content
    .split(/\r\n|\n|\r/)
    .map((line) => {
      if (line.trim() === SECTION_BEGIN) managed = true;
      if (!managed) return line;
      if (line.trim() === SECTION_END) managed = false;
      return "";
    })
    .join("\n");
}

function evidenceOf(
  scan: {
    ruleId: string;
    title: string;
    severity: InstructionEvidence["severity"];
    sources: readonly NonNullable<InstructionEvidence["source"]>[];
    replacement?: string | null;
  },
  item: InstructionEvidence,
): InstructionEvidence {
  const [source] = scan.sources;
  return {
    ...item,
    status: "finding",
    ruleId: scan.ruleId,
    title: scan.title,
    ...(scan.severity ? { severity: scan.severity } : {}),
    ...(source ? { source } : {}),
    ...(scan.replacement ? { replacement: scan.replacement } : {}),
  };
}

async function scanCandidate(file: string, candidate: Instruction, check: Checker): Promise<InstructionEvidence[]> {
  const item: InstructionEvidence = {
    path: file,
    section: [...candidate.sections],
    line: candidate.line,
    kind: candidate.kind,
    status: "no-data",
  };
  if ("reason" in candidate) return [{ ...item, status: candidate.kind, reason: candidate.reason }];
  try {
    if (candidate.kind === "package") {
      const { purl, version } = candidate.dependency;
      const result = check({ purl, ...(version ? { version } : {}) });
      if (result.findings.length) return result.findings.map((finding) => evidenceOf(finding, item));
      return [{ ...item, reason: result.status }];
    }
    const result = await checkSnippet({ path: candidate.path, content: candidate.content });
    return result.findings.length
      ? result.findings.map((finding) =>
          evidenceOf(finding, { ...item, line: item.line + (finding.location.line ?? 1) - 1 }),
        )
      : [{ ...item, reason: "no-lifecycle-evidence" }];
  } catch {
    return [{ ...item, status: "error", reason: "candidate-evaluation-failed" }];
  }
}

async function readFileCandidates(root: string, path: string, issues: InputIssue[]): Promise<Instruction[]> {
  const file = join(root, path);
  const physical = await realpath(file).catch(() => undefined);
  const content = physical === file ? await readRunnerText(file, 1_000_000) : undefined;
  if (content === undefined) {
    issues.push({ path, reason: physical && physical !== file ? "symlink" : "unreadable" });
    return [];
  }
  const parsed = extractAnswer(maskManaged(content));
  if (parsed.truncated) issues.push({ path, reason: "discovery-limit" });
  return parsed.blocks.flatMap(classifyInstruction);
}

export async function auditInstructions(target: string): Promise<InstructionReport> {
  const { root, candidates, issues } = await discoverInstructions(target);
  const active = await getActiveData();
  const check = createDependencyChecker(await bundledRules());
  const findings = new Map<string, InstructionEvidence>();
  let count = 0;
  outer: for (const { path } of candidates) {
    for (const candidate of await readFileCandidates(root, path, issues)) {
      if (++count > maxInputs) {
        issues.push({ path, reason: "discovery-limit" });
        break outer;
      }
      for (const evidence of await scanCandidate(path, candidate, check)) {
        const key = JSON.stringify([path, evidence.line, evidence.ruleId, evidence.status, evidence.reason]);
        if (!findings.has(key)) findings.set(key, evidence);
      }
    }
  }
  return {
    schemaVersion: "offing.instruction-audit.v1",
    ebbDataVersion: active.info.version,
    files: candidates,
    evidence: [...findings.values()],
    issues,
  };
}
