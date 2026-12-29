import { createDependencyChecker } from "../check-dependency.js";
import { checkSnippet } from "../check-snippet.js";
import type { EvidenceSource, Severity } from "../domain.js";
import { bundledRules } from "../ebb-data.js";
import { classifyInstruction, type Instruction } from "../instruction-audit/classify.js";
import { answerSourceLine, type AnswerBlock } from "./contracts.js";
import { snippetStagePath } from "./virtual-path.js";

export interface AnswerFinding {
  localLine: number;
  line: number;
  ruleId: string;
  title: string;
  severity: Severity;
  sources: EvidenceSource[];
  replacement?: string;
  suggestedVersion?: string;
  fixCommand?: string;
}

type Outcome = "checked" | "finding" | "version-dependent" | "no-data" | "unsupported" | "error";

export interface AnswerCheck {
  line: number;
  localLine?: number;
  outcome: Outcome;
  reason?: string;
  findings: AnswerFinding[];
}

type DependencyChecker = ReturnType<typeof createDependencyChecker>;
export interface AnswerScanners {
  snippet: typeof checkSnippet;
  dependency: (
    input: Parameters<DependencyChecker>[0],
  ) => ReturnType<DependencyChecker> | Promise<ReturnType<DependencyChecker>>;
}

async function dependency(input: Parameters<DependencyChecker>[0]) {
  return createDependencyChecker(await bundledRules())(input);
}

const defaultScanners: AnswerScanners = { snippet: checkSnippet, dependency };

function evidence(
  finding: Omit<AnswerFinding, "line" | "localLine" | "replacement"> & { replacement?: string | null },
  localLine: number,
  block: AnswerBlock,
): AnswerFinding {
  const { ruleId, title, severity, sources, replacement, suggestedVersion, fixCommand } = finding;
  return {
    localLine,
    line: answerSourceLine(block, localLine),
    ruleId,
    title,
    severity,
    sources,
    ...(replacement ? { replacement } : {}),
    ...(suggestedVersion ? { suggestedVersion } : {}),
    ...(fixCommand ? { fixCommand } : {}),
  };
}

function unsupported(line: number, reason: string, localLine?: number): AnswerCheck {
  return { line, ...(localLine === undefined ? {} : { localLine }), outcome: "unsupported", reason, findings: [] };
}

async function scanCandidate(
  block: AnswerBlock,
  candidate: Instruction,
  scanners: AnswerScanners,
): Promise<AnswerCheck> {
  const { line } = candidate;
  const localLine = Math.max(1, line - block.contentLine + 1);
  if ("reason" in candidate)
    return unsupported(line, candidate.reason, line < block.contentLine ? undefined : localLine);
  const position = { line, localLine };
  try {
    if (candidate.kind === "package") {
      const { purl, version } = candidate.dependency;
      const result = await scanners.dependency({ purl, ...(version ? { version } : {}) });
      const outcome =
        result.status === "affected" ? "finding" : result.status === "not-affected" ? "checked" : result.status;
      return { ...position, outcome, findings: result.findings.map((item) => evidence(item, localLine, block)) };
    }
    const path =
      candidate.kind === "runtime"
        ? candidate.path
        : snippetStagePath(block.language ?? "", candidate.path, candidate.content);
    if (!path) return unsupported(line, "unsupported-virtual-file", localLine);
    const result = await scanners.snippet({ path, content: candidate.content });
    const findings = result.findings.map((item) => evidence(item, localLine + (item.location.line ?? 1) - 1, block));
    return findings.length
      ? { ...position, outcome: "finding", findings }
      : { ...position, outcome: "checked", reason: "no-lifecycle-evidence", findings };
  } catch {
    return { ...position, outcome: "error", reason: "evaluation-failed", findings: [] };
  }
}

export async function scanAnswerBlock(block: AnswerBlock, limit: number, scanners = defaultScanners) {
  if (block.reason) return { checks: [unsupported(block.line, block.reason)], truncated: false };
  const candidates = classifyInstruction(block);
  const checks: AnswerCheck[] = [];
  for (const candidate of candidates.slice(0, limit)) checks.push(await scanCandidate(block, candidate, scanners));
  return {
    checks: checks.length ? checks : [unsupported(block.line, "no-recognized-command")],
    truncated: candidates.length > limit,
  };
}
