// Which releases are supported, and which exact tuples the compatibility rows admit.
import { sourcesOf, supportedVersions } from "@velella/ebb";
import { createCompatibilityReader, type CompatibilityRow, type CompatibilityTable } from "@velella/ebb/compat";
import { parseVersLenient, versContains } from "@velella/ebb/purl";

import { at, rangeMatches } from "./engine-util.js";
import { identityOf, type Domain } from "./paths-domains.js";
import { optimizeSupport } from "./support-optimizer.js";
import type { SupportOptimizerOptions, SupportOptimizerUnknown, SupportOptimizerWindow } from "./support-types.js";
import type {
  UpgradePathBlocker,
  UpgradePathBlockerReason,
  UpgradePathEvidence,
  UpgradePathSource,
} from "./paths-types.js";

const ALWAYS: readonly SupportOptimizerWindow[] = [{ from: "1000-01-01", to: "9999-12-30" }];

export type Block = (blocker: UpgradePathBlocker) => void;

export interface TupleContext {
  readonly domains: readonly Domain[];
  readonly shared: Omit<SupportOptimizerOptions, "components" | "minDays">;
  readonly tables: readonly CompatibilityTable[];
  readonly unsupported: ReadonlyMap<string, SupportOptimizerUnknown>;
  readonly allowUnsupported: boolean;
  readonly block: Block;
}

/** Support of every release, classified once by the shared optimizer. */
export function classifySupport(
  domains: readonly Domain[],
  shared: TupleContext["shared"],
): Map<string, SupportOptimizerUnknown> {
  const classified = optimizeSupport({
    ...shared,
    minDays: 0,
    maxStates: 1,
    tables: [],
    components: domains.map(({ purl, versions, component }) => ({
      purl,
      versions,
      ...(component.windows === undefined ? {} : { windows: component.windows }),
    })),
  });
  return new Map(classified.unknown.map((entry) => [`${entry.purl}@${entry.version}`, entry]));
}

function supportSources(context: TupleContext, purl: string, version: string): UpgradePathSource[] {
  const { asOf = "", rules } = context.shared;
  const custom = rules === undefined ? {} : { rules };
  const line = supportedVersions(purl, { asOf, ...custom }).lines.find((entry) => rangeMatches(entry.vers, version));
  if (!line?.ruleId) return [];
  return sourcesOf(line.ruleId, { asOf, ...custom }).sources.map(({ url, title, accessedAt }) => ({
    url,
    title,
    ...(accessedAt === undefined ? {} : { accessedAt }),
  }));
}

function blockerReason(entry: SupportOptimizerUnknown): UpgradePathBlockerReason {
  if (entry.reason === "support-ended") return "expired";
  if (entry.reason === "not-yet-supported" || entry.reason === "no-active-window") return "unsupported";
  return "unknown-support";
}

/** Releases a step enters must be supported; releases kept from the start are tolerated. */
export function supportAllows(context: TupleContext, tuple: readonly string[]): boolean {
  let allowed = true;
  context.domains.forEach((domain, index) => {
    const version = at(tuple, index);
    if (version === domain.start) return;
    const entry = context.unsupported.get(`${domain.purl}@${version}`);
    if (!entry || context.allowUnsupported) return;
    allowed = false;
    const reason = blockerReason(entry);
    const cite = reason === "expired" && domain.component.windows === undefined;
    context.block({
      reason,
      pair: [{ purl: domain.purl, version }],
      detail: entry.detail,
      sources: cite ? supportSources(context, domain.purl, version) : [],
    });
  });
  return allowed;
}

interface Verdict {
  readonly versions: ReadonlyMap<string, string>;
  readonly admitted: boolean;
  readonly proof: UpgradePathEvidence[];
  explained: boolean;
}

function selectedRows(
  context: TupleContext,
  reader: ReturnType<typeof createCompatibilityReader>,
  subject: string,
  version: string,
): CompatibilityRow[] {
  const { evidence, scope } = context.shared;
  const rows = reader
    .requirementsOf(subject, version)
    .filter(
      (row) => (evidence === "all" || row.kind === evidence) && (scope === "*" || (row.scope ?? "runtime") === scope),
    );
  const documented = rows.filter((row) => row.kind === "documented");
  return documented.length ? documented : [...rows];
}

/** Records the row as proof when the tuple meets it, or its unmet requirements as blockers. */
function explainRow(
  context: TupleContext,
  verdict: Verdict,
  subject: string,
  subjectVersion: string,
  row: CompatibilityRow,
): void {
  const failed = row.requires.filter((requirement) => {
    const other = verdict.versions.get(identityOf(requirement.purl));
    return other === undefined || !versContains(parseVersLenient(requirement.vers), other);
  });
  const detail = `${subject}@${subjectVersion} requires ${row.requires.map((r) => `${r.purl} ${r.vers}`).join(" and ")}.`;
  if (failed.length === 0) verdict.proof.push({ detail, source: row.source });
  if (verdict.admitted) return;
  for (const requirement of failed) {
    const purl = identityOf(requirement.purl);
    const other = verdict.versions.get(purl);
    verdict.explained = true;
    context.block({
      reason: other === undefined ? "missing-evidence" : "incompatible",
      pair: [{ purl: subject, version: subjectVersion }, ...(other === undefined ? [] : [{ purl, version: other }])],
      detail,
      sources: [row.source],
    });
  }
}

function evaluateTuple(
  context: TupleContext,
  reader: ReturnType<typeof createCompatibilityReader>,
  tuple: readonly string[],
): UpgradePathEvidence[] | null {
  const verdict = optimizeSupport({
    ...context.shared,
    minDays: 0,
    tables: context.tables,
    components: context.domains.map(({ purl }, index) => ({
      purl,
      versions: [at(tuple, index)],
      windows: { [at(tuple, index)]: ALWAYS },
    })),
  });
  const state: Verdict = {
    versions: new Map(context.domains.map((domain, index) => [domain.purl, at(tuple, index)])),
    admitted: verdict.ranked.length > 0,
    proof: [],
    explained: false,
  };
  for (const [subject, version] of state.versions) {
    for (const row of selectedRows(context, reader, subject, version)) {
      explainRow(context, state, subject, version, row);
    }
  }
  if (state.admitted) return state.proof;
  if (!state.explained) {
    for (const entry of verdict.unknown) {
      const pair = [{ purl: entry.purl, version: entry.version }];
      context.block({ reason: "missing-evidence", pair, detail: entry.detail, sources: [] });
    }
  }
  return null;
}

/** Returns the rows that admit a tuple, or null after recording the blocking pairs. Results are cached. */
export function compatibilityChecker(context: TupleContext) {
  const reader = createCompatibilityReader(context.tables);
  const cache = new Map<string, UpgradePathEvidence[] | null>();
  return (tuple: readonly string[]): UpgradePathEvidence[] | null => {
    const key = tuple.join("\u0000");
    const cached = cache.get(key);
    if (cached !== undefined) return cached;
    const result = evaluateTuple(context, reader, tuple);
    cache.set(key, result);
    return result;
  };
}
