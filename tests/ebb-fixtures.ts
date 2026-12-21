import type { RegistryV2Rule } from "@velella/ebb/registry";

/** Keep coverage for the curated migration packets as Ebb adds evidence-only rules. */
export function curatedRules(rules: readonly RegistryV2Rule[]) {
  return rules.filter((rule) => rule.migration);
}
