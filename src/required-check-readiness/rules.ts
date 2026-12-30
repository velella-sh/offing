export interface RequiredChecks {
  source: string;
  branch: string;
  checks: readonly string[];
  queue: boolean | null;
}

export type RulesEvidence =
  | { status: "available"; value: RequiredChecks }
  | { status: "unknown"; reason: "absent" | "access-denied" | "invalid" | "different-branch" };

export function requiredChecks(input: unknown, branch: string): RulesEvidence {
  if (input === undefined) return { status: "unknown", reason: "absent" };
  if (typeof input !== "object" || input === null) return { status: "unknown", reason: "invalid" };
  if ("status" in input && input.status === "access-denied") return { status: "unknown", reason: "access-denied" };
  const fields: Record<string, unknown> = Object.fromEntries(Object.entries(input));
  const { source, branch: appliesTo, checks, queue } = fields;
  if (
    typeof source !== "string" ||
    !source ||
    typeof appliesTo !== "string" ||
    !Array.isArray(checks) ||
    !checks.every((value): value is string => typeof value === "string" && value !== "") ||
    (queue !== null && typeof queue !== "boolean")
  )
    return { status: "unknown", reason: "invalid" };
  if (appliesTo !== branch) return { status: "unknown", reason: "different-branch" };
  return { status: "available", value: { source, branch, checks: [...new Set(checks)].sort(), queue } };
}
