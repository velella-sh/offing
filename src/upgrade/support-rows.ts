import type { CompatibilityRow, CompatibilityTable, EvidenceFilter } from "@velella/ebb/compat";
import {
  formatVers,
  normalizePurl,
  parsePurl,
  parseVersLenient,
  purlIdentity,
  type VersRange,
} from "@velella/ebb/purl";

import { compareText, rangeMatches } from "./engine-util.js";

export interface CompiledRequirement {
  readonly purl: string;
  readonly range: VersRange;
  readonly vers: string;
}

export interface ActiveRow {
  readonly row: CompatibilityRow;
  readonly id: string;
  readonly sourceId: string;
  readonly lineage: string;
  readonly subject: string;
  readonly subjectRange: VersRange;
  readonly kind: "documented" | "declared";
  readonly requirements: readonly CompiledRequirement[];
}

export interface RowFilter {
  readonly asOf: string;
  readonly observedAt: string | null;
  readonly evidence: EvidenceFilter;
  readonly scope: string;
}

export interface CompiledRows {
  readonly bySubject: Map<string, ActiveRow[]>;
  readonly tableSubjects: Set<string>;
}

function identityOf(purl: string): string {
  return purlIdentity(parsePurl(normalizePurl(purl)));
}

function hashText(value: string): string {
  let digest = 0x811c9dc5;
  for (let index = 0; index < value.length; index++) {
    digest ^= value.charCodeAt(index);
    digest = Math.imul(digest, 0x01000193) >>> 0;
  }
  return digest.toString(16).padStart(8, "0");
}

/** The fields that make two rows without an explicit id the same or different. */
function rowContent(
  row: CompatibilityRow,
  subject: string,
  subjectRange: VersRange,
  requirements: readonly CompiledRequirement[],
): string {
  return JSON.stringify({
    subject,
    subjectVers: formatVers(subjectRange),
    kind: row.kind,
    scope: row.scope ?? "runtime",
    requires: requirements.map(({ purl, range }) => [purl, formatVers(range)]).sort(),
    source: [
      row.source.id ?? row.source.lineage ?? row.source.url,
      row.source.url,
      row.source.title,
      row.source.accessedAt,
    ],
    note: row.note ?? null,
    effectiveFrom: row.effectiveFrom ?? null,
    effectiveTo: row.effectiveTo ?? null,
    effectiveAt: row.effectiveAt ?? null,
    observedAt: row.observedAt ?? null,
    revision: row.revision ?? null,
    supersedes: row.supersedes ?? null,
    withdrawn: row.withdrawn ?? false,
  });
}

function compileRow(row: CompatibilityRow, subject: string): ActiveRow {
  const subjectRange = parseVersLenient(row.subjectVers);
  const requirements = row.requires.map((requirement) => ({
    purl: identityOf(requirement.purl),
    range: parseVersLenient(requirement.vers),
    vers: requirement.vers,
  }));
  const sourceId = row.source.id ?? `source-${hashText(row.source.url)}`;
  const lineage = row.source.lineage ?? row.source.id ?? row.source.url;
  const content = rowContent(row, subject, subjectRange, requirements);
  const id = row.id ?? `${sourceId}:${row.revision ?? hashText(content)}`;
  return { row, id, sourceId, lineage, subject, subjectRange, kind: row.kind, requirements };
}

/** Rows retired by a newer row of the same lineage, and rows that claim to supersede another lineage. */
function supersession(rows: readonly ActiveRow[]): { superseded: Set<ActiveRow>; rejected: Set<ActiveRow> } {
  const superseded = new Set<ActiveRow>();
  const rejected = new Set<ActiveRow>();
  for (const entry of rows) {
    const reference = entry.row.supersedes;
    if (reference === undefined) continue;
    const referenced = rows.filter(
      (target) =>
        target !== entry &&
        (target.id === reference || target.row.revision === reference || target.sourceId === reference),
    );
    const sameLineage = referenced.filter((target) => target.lineage === entry.lineage);
    for (const target of sameLineage) superseded.add(target);
    if (sameLineage.length === 0 && referenced.length > 0) rejected.add(entry);
  }
  return { superseded, rejected };
}

function inEffect(row: CompatibilityRow, asOf: string): boolean {
  if (row.withdrawn === true) return false;
  if (row.effectiveAt !== undefined && row.effectiveAt !== asOf) return false;
  if (row.effectiveFrom !== undefined && asOf < row.effectiveFrom) return false;
  return !(row.effectiveTo !== undefined && asOf > row.effectiveTo);
}

function admitted(entry: ActiveRow, filter: RowFilter): boolean {
  if (!inEffect(entry.row, filter.asOf)) return false;
  if (filter.evidence !== "all" && entry.kind !== filter.evidence) return false;
  const observed = entry.row.observedAt ?? entry.row.source.accessedAt;
  return filter.observedAt === null || !(observed > filter.observedAt);
}

function groupBySubject(
  tables: readonly CompatibilityTable[],
  scope: string,
): { grouped: Map<string, ActiveRow[]>; tableSubjects: Set<string> } {
  const grouped = new Map<string, ActiveRow[]>();
  const tableSubjects = new Set<string>();
  for (const row of tables.flatMap((table) => table.rows)) {
    const subject = identityOf(row.subject);
    tableSubjects.add(subject);
    if (scope !== "*" && (row.scope ?? "runtime") !== scope) continue;
    const bucket = grouped.get(subject) ?? [];
    bucket.push(compileRow(row, subject));
    grouped.set(subject, bucket);
  }
  return { grouped, tableSubjects };
}

export function compileRows(tables: readonly CompatibilityTable[], filter: RowFilter): CompiledRows {
  const { grouped, tableSubjects } = groupBySubject(tables, filter.scope);
  const bySubject = new Map<string, ActiveRow[]>();
  for (const [subject, rows] of grouped) {
    const { superseded, rejected } = supersession(rows);
    const active = rows.filter((entry) => !rejected.has(entry) && !superseded.has(entry) && admitted(entry, filter));
    active.sort((left, right) => compareText(left.id, right.id));
    bySubject.set(subject, active);
  }
  return { bySubject, tableSubjects };
}

/** Rows covering a version; documented rows take precedence over declared ones. */
export function applicableRows(
  rowsBySubject: ReadonlyMap<string, ActiveRow[]>,
  subject: string,
  version: string,
): ActiveRow[] {
  const covering = (rowsBySubject.get(subject) ?? []).filter((row) => rangeMatches(row.subjectRange, version));
  const documented = covering.filter((row) => row.kind === "documented");
  return documented.length > 0 ? documented : covering;
}
