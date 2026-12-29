import { getActiveData } from "../ebb-data.js";
import { extractAnswer } from "./extract.js";
import type { AnswerBlockReport, AnswerReport } from "./report.js";
import { scanAnswerBlock, type AnswerScanners } from "./scan.js";

const MAX_ANSWER_CHECKS = 300;

function countBlocks(blocks: AnswerBlockReport[]): AnswerReport["counts"] {
  const counts = { checked: 0, withFindings: 0, skipped: 0, errors: 0 };
  for (const { checks } of blocks) {
    if (checks.some(({ outcome }) => outcome !== "unsupported" && outcome !== "error")) counts.checked += 1;
    else if (checks.every(({ outcome }) => outcome === "unsupported")) counts.skipped += 1;
    if (checks.some(({ outcome }) => outcome === "finding")) counts.withFindings += 1;
    if (checks.some(({ outcome }) => outcome === "error")) counts.errors += 1;
  }
  return counts;
}

export async function checkAnswer(content: string, scanners?: AnswerScanners): Promise<AnswerReport> {
  const { info } = await getActiveData();
  const extracted = extractAnswer(content);
  const blocks: AnswerBlockReport[] = [];
  let remaining = MAX_ANSWER_CHECKS;
  let truncated: AnswerReport["truncated"] = extracted.truncated;
  for (const block of extracted.blocks) {
    if (!remaining) {
      truncated = "check-limit";
      break;
    }
    const { number, kind, line, contentLine, virtualPath } = block;
    const scanned = await scanAnswerBlock(block, remaining, scanners);
    remaining -= scanned.checks.length;
    blocks.push({
      number,
      kind,
      line,
      contentLine,
      ...(virtualPath ? { virtualPath } : {}),
      checks: scanned.checks,
    });
    if (scanned.truncated) {
      truncated = "check-limit";
      break;
    }
  }
  return {
    schemaVersion: "offing.answer-check.v1",
    ebbDataVersion: info.version,
    ...(truncated ? { truncated } : {}),
    counts: countBlocks(blocks),
    blocks,
  };
}
