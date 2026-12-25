// Normalizes the query into one ordered version domain per component.
import { bundledCompatibilityTables, type CompatibilityRow, type CompatibilityTable } from "@velella/ebb/compat";
import { normalizePurl, parsePurl, parseVersLenient, purlIdentity, versionScheme } from "@velella/ebb/purl";
import { SCHEMES_BY_PURL_TYPE } from "@velella/ebb/registry";

import type { UpgradePathComponent } from "./upgrade-paths.js";

export interface Domain {
  readonly purl: string;
  readonly component: UpgradePathComponent;
  readonly start: string;
  readonly target: string | undefined;
  readonly versions: readonly string[];
  readonly compare: (left: string, right: string) => number;
}

export function identityOf(purl: string): string {
  return purlIdentity(parsePurl(normalizePurl(purl)));
}

export function byIdentity(record: Readonly<Record<string, string>>, label: string): Map<string, string> {
  if (!record || typeof record !== "object" || Array.isArray(record)) {
    throw new TypeError(`options.${label} must be an object keyed by PURL.`);
  }
  const result = new Map<string, string>();
  for (const [purl, version] of Object.entries(record)) {
    if (typeof version !== "string" || version.trim() === "") {
      throw new TypeError(`options.${label} versions must be non-empty strings.`);
    }
    result.set(identityOf(purl), version);
  }
  return result;
}

function knownPurls(
  components: readonly UpgradePathComponent[],
  start: ReadonlyMap<string, string>,
  target: ReadonlyMap<string, string>,
): Set<string> {
  const purls = components.map((component) => identityOf(component.purl));
  const known = new Set(purls);
  if (known.size !== purls.length) throw new TypeError("upgradePaths components must be unique.");
  for (const purl of [...start.keys(), ...target.keys()]) {
    if (!known.has(purl)) throw new TypeError(`${purl} is in start or target but not in components.`);
  }
  return known;
}

/** The tables cut down to the queried components, and which component each kept row is about. */
function relevantTables(tables: readonly CompatibilityTable[], known: ReadonlySet<string>) {
  const subjectOf = new Map<CompatibilityRow, string>();
  const relevant = tables.map((table) => ({
    ...table,
    rows: table.rows.filter((row) => {
      const subject = identityOf(row.subject);
      if (!known.has(subject)) return false;
      subjectOf.set(row, subject);
      return true;
    }),
  }));
  return { tables: relevant, subjectOf };
}

function domainOf(
  component: UpgradePathComponent,
  start: ReadonlyMap<string, string>,
  target: ReadonlyMap<string, string>,
  row: CompatibilityRow | undefined,
): Domain {
  const purl = identityOf(component.purl);
  const from = start.get(purl);
  if (from === undefined) throw new TypeError(`options.start is missing ${purl}.`);
  if (!Array.isArray(component.versions) || component.versions.length === 0) {
    throw new TypeError(`Component ${purl} versions must be a non-empty array of strings.`);
  }
  const scheme = row
    ? parseVersLenient(row.subjectVers).scheme
    : (SCHEMES_BY_PURL_TYPE[parsePurl(purl).type]?.[0] ?? "semver");
  const compare = (left: string, right: string) => versionScheme(scheme).compare(left, right);
  const published = component.versions as readonly string[];
  const versions = [...new Set([...published, from])].sort(compare);
  return { purl, component, start: from, target: target.get(purl), versions, compare };
}

export function buildDomains(
  components: readonly UpgradePathComponent[],
  start: ReadonlyMap<string, string>,
  target: ReadonlyMap<string, string>,
  supplied: readonly CompatibilityTable[] | undefined,
): { domains: Domain[]; tables: CompatibilityTable[] } {
  const known = knownPurls(components, start, target);
  const { tables, subjectOf } = relevantTables(supplied ?? bundledCompatibilityTables(), known);
  const rowBySubject = new Map([...subjectOf].reverse().map(([row, subject]) => [subject, row]));
  const domains = components
    .map((component) => domainOf(component, start, target, rowBySubject.get(identityOf(component.purl))))
    .sort((left, right) => (left.purl < right.purl ? -1 : 1));
  return { domains, tables };
}
