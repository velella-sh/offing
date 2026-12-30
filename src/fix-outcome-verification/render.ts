import type { FixEvaluation } from "./verify.js";

export function renderFixEvaluation(result: FixEvaluation): string {
  if (result.status === "unavailable") return `Fix verification unavailable (${result.reason}).`;
  const { resolved, remaining, unknown, introduced, unrelated } = result.outcomes;
  return [
    `Fix verification: ${resolved} resolved, ${remaining} remaining, ${unknown} ambiguous, ${introduced} introduced, ${unrelated} unrelated.`,
    resolved + remaining + unknown === 0 ? "No attributable targets." : "",
    `Repeatable: ${result.repeatable ? "yes" : "no"}.`,
  ]
    .filter(Boolean)
    .join("\n");
}

export function fixVerified(result: FixEvaluation): boolean {
  if (result.status !== "evaluated" || !result.repeatable) return false;
  const { resolved, remaining, unknown, introduced } = result.outcomes;
  return resolved > 0 && remaining === 0 && unknown === 0 && introduced === 0;
}
