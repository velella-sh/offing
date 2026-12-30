import { commitmentState, type Runtime, type SupportDeclaration } from "./commitments.js";
import type { Coverage, CoverageRow } from "./coverage.js";

type SupportStatus = ReturnType<typeof commitmentState>;

export interface SupportCoverageReview {
  runtime: Runtime;
  workspace: string;
  version: string;
  reason: "coverage-regression" | "scope-reduced" | "coverage-unknown" | "declared-not-covered" | "conflicting-sources";
  trigger: string;
  support: SupportStatus;
  before: SupportDeclaration[];
  after: SupportDeclaration[];
  lost: CoverageRow[];
  retained: CoverageRow[];
  reviewOptions: ("restore-tests" | "revise-support-scope")[];
}

interface Scope {
  runtime: Runtime;
  workspace: string;
  version: string;
}

function scopeKey({ runtime, workspace, version }: Scope): string {
  return JSON.stringify([runtime, workspace, version]);
}

function sources(scope: Scope, declarations: readonly SupportDeclaration[]): SupportDeclaration[] {
  return declarations.filter(
    ({ runtime, workspace, source, value }) =>
      runtime === scope.runtime &&
      workspace === scope.workspace &&
      (source === "manifest-constraint" || value === scope.version),
  );
}

interface Snapshot {
  coverage: Coverage;
  declarations: readonly SupportDeclaration[];
}

function evidenceFor(
  scope: Scope,
  snapshot: Snapshot,
): { rows: CoverageRow[]; declarations: SupportDeclaration[]; support: SupportStatus } {
  const rows = snapshot.coverage.rows.filter((row) => scopeKey(row) === scopeKey(scope));
  const declarations = sources(scope, snapshot.declarations);
  return { rows, declarations, support: commitmentState(declarations, scope.version) };
}

function reasonFor(
  previous: SupportStatus,
  current: SupportStatus,
  wasCovered: boolean,
  uncertain: boolean,
): SupportCoverageReview["reason"] | undefined {
  if (current === "conflicting") return "conflicting-sources";
  if (current === "unknown") return "coverage-unknown";

  if (wasCovered && previous === "allowed-by-manifest" && current === "undeclared") return "scope-reduced";
  if (current === "undeclared") return undefined;
  if (uncertain) return "coverage-unknown";
  if (wasCovered) return "coverage-regression";
  return current === "committed" ? "declared-not-covered" : undefined;
}

function reviewScope(scope: Scope, before: Snapshot, after: Snapshot): SupportCoverageReview[] {
  const prior = evidenceFor(scope, before);
  const current = evidenceFor(scope, after);
  const triggers = new Set(
    prior.rows.filter((row) => row.configuration === "configured").map(({ trigger }) => trigger),
  );
  if (current.support === "committed" || current.support === "conflicting") triggers.add("pull_request");
  return [...triggers].sort().flatMap((trigger) => {
    const covered = current.rows.some((row) => row.trigger === trigger && row.configuration === "configured");
    if (covered && current.support !== "conflicting") return [];
    const lost = prior.rows.filter((row) => row.trigger === trigger && row.configuration === "configured");
    const unknown = after.coverage.unknown.some((gap) => gap.trigger === trigger);
    const conditional = current.rows.some((row) => row.trigger === trigger);
    const revisedPolicy =
      current.declarations.length > 0 &&
      after.declarations.some(
        ({ source, runtime, workspace }) =>
          source === "explicit-commitment" && runtime === scope.runtime && workspace === scope.workspace,
      );
    const reason =
      !covered &&
      lost.length > 0 &&
      revisedPolicy &&
      prior.support === "committed" &&
      current.support === "allowed-by-manifest"
        ? "scope-reduced"
        : reasonFor(prior.support, current.support, lost.length > 0, unknown || conditional);
    return reason
      ? [
          {
            ...scope,
            trigger,
            reason,
            support: current.support,
            before: prior.declarations,
            after: current.declarations,
            lost: covered ? [] : lost,
            retained: current.rows,
            reviewOptions: reason === "coverage-regression" ? ["restore-tests", "revise-support-scope"] : [],
          },
        ]
      : [];
  });
}

export function reviewSupportCoverage(before: Snapshot, after: Snapshot): SupportCoverageReview[] {
  const scopes = new Map<string, Scope>();
  for (const { runtime, workspace, version } of before.coverage.rows)
    scopes.set(scopeKey({ runtime, workspace, version }), { runtime, workspace, version });
  for (const { runtime, workspace, value, source } of after.declarations) {
    if (source !== "explicit-commitment") continue;
    const scope = { runtime, workspace, version: value };
    scopes.set(scopeKey(scope), scope);
  }
  return [...scopes]
    .sort(([left], [right]) => (left < right ? -1 : Number(left > right)))
    .flatMap(([, scope]) => reviewScope(scope, before, after));
}
