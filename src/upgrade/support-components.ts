// Validates each component and reduces its published versions to supported candidates.
import { EbbError } from "@velella/ebb/errors";
import {
  hasVersionScheme,
  normalizePurl,
  parsePurl,
  parseVersLenient,
  purlIdentity,
  validateVersVersions,
  versContains,
  versionScheme,
  type VersRange,
} from "@velella/ebb/purl";
import { SCHEMES_BY_PURL_TYPE, type RegistryV2Rule } from "@velella/ebb/registry";

import { errorText } from "./engine-util.js";
import type {
  SupportOptimizerComponent,
  SupportOptimizerResult,
  SupportOptimizerUnknown,
  SupportOptimizerUnknownReason,
} from "./support-optimizer.js";
import type { ActiveRow } from "./support-rows.js";
import { candidateFor, type Candidate, type WindowQuery } from "./support-windows.js";

export interface ComponentEntry {
  readonly component: SupportOptimizerComponent;
  readonly purl: string;
  readonly domain: Candidate[];
}

export interface ComponentContext {
  readonly asOf: string;
  readonly ltsOnly: boolean;
  readonly rules: readonly RegistryV2Rule[] | undefined;
  readonly bySubject: ReadonlyMap<string, ActiveRow[]>;
  readonly unknown: SupportOptimizerUnknown[];
}

export interface Components {
  readonly byPurl: Map<string, ComponentEntry>;
  readonly normalized: SupportOptimizerResult["query"]["components"][number][];
}

function componentScheme(
  component: SupportOptimizerComponent,
  type: string,
  rows: readonly ActiveRow[] | undefined,
): string {
  if (component.vers !== undefined) {
    try {
      const parsed = parseVersLenient(component.vers);
      if (hasVersionScheme(parsed.scheme)) return parsed.scheme;
    } catch {
      // Invalid VERS is reported below when parsing the supplied constraint.
    }
  }
  const rowScheme = rows?.[0]?.subjectRange.scheme;
  if (rowScheme !== undefined) return rowScheme;
  return SCHEMES_BY_PURL_TYPE[type]?.[0] ?? "semver";
}

function isText(value: unknown): boolean {
  return typeof value === "string" && value.trim() !== "";
}

function isTextList(value: unknown): boolean {
  return Array.isArray(value) && value.every(isText);
}

function requireShape(component: SupportOptimizerComponent): void {
  if (!component || typeof component !== "object") throw new TypeError("Each component must be an object.");
  const { purl, versions, lts, current } = component;
  if (!isText(purl)) throw new TypeError("Each component purl must be a non-empty string.");
  if (!isTextList(versions) || versions.length === 0) {
    throw new TypeError(`Component ${purl} versions must be a non-empty array of strings.`);
  }
  if (lts !== undefined && !isTextList(lts)) {
    throw new TypeError(`Component ${purl} lts must be an array of non-empty strings.`);
  }
  if (current !== undefined && !isText(current)) {
    throw new TypeError(`Component ${purl} current must be a non-empty string.`);
  }
}

function requireWindows(component: SupportOptimizerComponent, purl: string): void {
  const windows: unknown = component.windows;
  if (windows !== undefined && (typeof windows !== "object" || windows === null || Array.isArray(windows))) {
    throw new TypeError(`Component ${purl} windows must be an object keyed by version.`);
  }
}

function constraintOf(component: SupportOptimizerComponent, purl: string): VersRange | undefined {
  if (component.vers === undefined) return undefined;
  if (!isText(component.vers)) throw new TypeError(`Component ${purl} vers must be a non-empty string.`);
  const range = parseVersLenient(component.vers);
  validateVersVersions(range);
  return range;
}

type Reject = (version: string, reason: SupportOptimizerUnknownReason, detail: string) => void;

function withinConstraint(range: VersRange, text: string, version: string, reject: Reject): boolean {
  let matches: boolean;
  try {
    matches = versContains(range, version);
  } catch (error) {
    const detail = `Version ${version} is not valid in scheme ${range.scheme}: ${errorText(error)}`;
    reject(version, "invalid-version", detail);
    return false;
  }
  if (!matches) reject(version, "outside-vers", `Version ${version} does not satisfy ${text}.`);
  return matches;
}

/** The versions a pin or constraint leaves; a pin is kept even when outside the constraint. */
function selectVersions(
  component: SupportOptimizerComponent,
  purl: string,
  versions: readonly string[],
  range: VersRange | undefined,
  reject: Reject,
): string[] {
  const { pin, vers } = component;
  if (pin !== undefined) {
    if (!isText(pin)) throw new TypeError(`Component ${purl} pin must be a non-empty string.`);
    if (versions.includes(pin)) return [pin];
    reject(pin, "pin-not-published", `Pinned version ${pin} is not in the supplied published versions for ${purl}.`);
    return [];
  }
  if (range === undefined || vers === undefined) return [...versions];
  return versions.filter((version) => withinConstraint(range, vers, version, reject));
}

function schemeAccepts(version: string, scheme: string, reject: Reject): boolean {
  try {
    versionScheme(scheme).compare(version, version);
    return true;
  } catch (error) {
    reject(version, "invalid-version", `Version ${version} is not valid in scheme ${scheme}: ${errorText(error)}`);
    return false;
  }
}

function candidatesFor(
  context: ComponentContext,
  component: SupportOptimizerComponent,
  purl: string,
  type: string,
  versions: readonly string[],
): Candidate[] {
  const reject: Reject = (version, reason, detail) => {
    context.unknown.push({ purl, version, reason, detail });
  };
  const scheme = componentScheme(component, type, context.bySubject.get(purl));
  const selected = selectVersions(component, purl, versions, constraintOf(component, purl), reject);
  requireWindows(component, purl);
  const query: WindowQuery = {
    purl,
    asOf: context.asOf,
    ltsOnly: context.ltsOnly,
    ltsSet: component.lts === undefined ? undefined : new Set(component.lts),
    explicit: component.windows,
    rules: context.rules,
    unknown: context.unknown,
  };
  return selected
    .filter((version) => schemeAccepts(version, scheme, reject))
    .map((version) => candidateFor(query, version))
    .filter((candidate): candidate is Candidate => candidate !== undefined);
}

export function buildComponents(list: readonly SupportOptimizerComponent[], context: ComponentContext): Components {
  const byPurl: Components["byPurl"] = new Map();
  const normalized: Components["normalized"] = [];
  for (const component of list) {
    requireShape(component);
    const parsed = parsePurl(normalizePurl(component.purl));
    const purl = purlIdentity(parsed);
    if (byPurl.has(purl)) throw new EbbError("invalid-purl", `Duplicate component PURL "${purl}".`);
    const versions = [...new Set(component.versions)];
    byPurl.set(purl, { component, purl, domain: candidatesFor(context, component, purl, parsed.type, versions) });
    normalized.push({
      purl,
      versions,
      pin: component.pin ?? null,
      vers: component.vers ?? null,
      current: component.current ?? null,
    });
  }
  return { byPurl, normalized };
}
