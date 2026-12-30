import type { EventRefs, RefOptions } from "../ci-gate/context.js";
import { resolveCiRange, type Range } from "../ci-gate/refs.js";

const maxAttempts = 3;
const defaultAttempts = 2;
const defaultBudgetMs = 60_000;

export interface FetchOptions extends RefOptions {
  attempts?: number | undefined;
  budgetMs?: number | undefined;
}

export interface FetchedRefs {
  range: Range;
  attempts: number;
  missing?: "base" | "head";
}

function missingCommit(range: Range): "base" | "head" | undefined {
  if (range.kind !== "inconclusive") return undefined;
  if (range.reason === "base-unavailable") return "base";
  return range.reason === "head-unavailable" ? "head" : undefined;
}

/**
 * The network half of an incremental review, apart from the offline scan. It fetches only the exact commits the
 * event names, and only when `historyDepth` asks for it; it never unshallows. A commit still absent after the
 * attempt and time budget is reported as missing.
 */
export function fetchCiRefs(root: string, event: EventRefs, options: FetchOptions, now = Date.now): FetchedRefs {
  const deadline = now() + (options.budgetMs ?? defaultBudgetMs);
  const limit =
    options.historyDepth === undefined ? 1 : Math.min(Math.max(options.attempts ?? defaultAttempts, 1), maxAttempts);
  let range = resolveCiRange(root, event, options);
  let attempts = 1;
  while (attempts < limit && missingCommit(range) && now() < deadline) {
    range = resolveCiRange(root, event, options);
    attempts++;
  }
  const missing = missingCommit(range);
  return { range, attempts, ...(missing ? { missing } : {}) };
}
