import { isRecord } from "./github-api-values.js";

// Add the field required by the current validator to a verified historical registry.
export function withLegacyProvenance(value: unknown): unknown {
  if (!isRecord(value) || !Array.isArray(value.rules)) return value;
  return {
    ...value,
    rules: value.rules.map((rule: unknown) => {
      if (!isRecord(rule) || !isRecord(rule.provenance) || "method" in rule.provenance) return rule;
      const method = typeof rule.provenance.importer === "string" ? "imported" : "manual";
      return { ...rule, provenance: { ...rule.provenance, method } };
    }),
  };
}
