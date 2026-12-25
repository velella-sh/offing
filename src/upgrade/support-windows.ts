// Turns one published version into the window of documented support that covers the evaluation day.
import { supportedVersions } from "@velella/ebb";
import { EbbError } from "@velella/ebb/errors";
import type { RegistryV2Rule } from "@velella/ebb/registry";

import { compareText, rangeMatches } from "./engine-util.js";
import type {
  SupportOptimizerUnknown,
  SupportOptimizerUnknownReason,
  SupportOptimizerWindow,
} from "./support-optimizer.js";

export interface Interval {
  readonly start: string;
  readonly end: string;
}

export interface Candidate {
  readonly purl: string;
  readonly version: string;
  readonly windows: readonly Interval[];
  readonly lts: boolean;
}

export interface WindowQuery {
  readonly purl: string;
  readonly asOf: string;
  readonly ltsOnly: boolean;
  readonly ltsSet: ReadonlySet<string> | undefined;
  readonly explicit: Readonly<Record<string, readonly SupportOptimizerWindow[]>> | undefined;
  readonly rules: readonly RegistryV2Rule[] | undefined;
  readonly unknown: SupportOptimizerUnknown[];
  lines?: ReturnType<typeof supportedVersions>;
}

const MS_PER_DAY = 86_400_000;

export function requireDate(value: string, label: string): void {
  if (typeof value !== "string" || !/^\d{4}-\d{2}-\d{2}$/u.test(value)) {
    throw new EbbError(
      "invalid-date",
      `${label} must be a UTC calendar day (YYYY-MM-DD), received "${String(value)}".`,
    );
  }
  const day = new Date(`${value}T00:00:00Z`);
  if (!Number.isFinite(day.getTime()) || day.toISOString().slice(0, 10) !== value) {
    throw new EbbError("invalid-date", `${label} must be a real UTC calendar day (YYYY-MM-DD), received "${value}".`);
  }
}

function addDays(date: string, days: number): string {
  const next = new Date(Date.parse(`${date}T00:00:00Z`) + days * MS_PER_DAY).toISOString();
  if (!/^\d{4}-\d{2}-\d{2}T/u.test(next)) {
    throw new EbbError("invalid-date", `Support window end ${date} + ${days} day(s) exceeds four-digit UTC days.`);
  }
  return next.slice(0, 10);
}

export function diffDays(from: string, to: string): number {
  return Math.round((Date.parse(`${to}T00:00:00Z`) - Date.parse(`${from}T00:00:00Z`)) / MS_PER_DAY);
}

function mergeIntervals(intervals: readonly Interval[]): Interval[] {
  const sorted = [...intervals].sort(
    (left, right) => compareText(left.start, right.start) || compareText(left.end, right.end),
  );
  const merged: Interval[] = [];
  for (const interval of sorted) {
    const last = merged[merged.length - 1];
    if (last && interval.start <= last.end) {
      if (interval.end > last.end) merged[merged.length - 1] = { start: last.start, end: interval.end };
      continue;
    }
    merged.push({ ...interval });
  }
  return merged;
}

export function activeInterval(windows: readonly Interval[], asOf: string): Interval | undefined {
  return windows.find((window) => window.start <= asOf && asOf < window.end);
}

/** One inclusive window as a half-open interval, or undefined when its end day is unknown. */
function explicitInterval(window: SupportOptimizerWindow, label: string): Interval | undefined {
  if (!window || typeof window !== "object") throw new TypeError("Support window entries must be objects.");
  if (typeof window.from !== "string") {
    throw new EbbError("invalid-date", `Support window for ${label} is missing from.`);
  }
  requireDate(window.from, `Support window from for ${label}`);
  if (window.to === undefined || window.to === null) return undefined;
  requireDate(window.to, `Support window to for ${label}`);
  if (window.from > window.to) {
    throw new EbbError(
      "invalid-date",
      `Support window for ${label} ends before it starts (${window.from}..${window.to}).`,
    );
  }
  return { start: window.from, end: addDays(window.to, 1) };
}

function reject(query: WindowQuery, version: string, reason: SupportOptimizerUnknownReason, detail: string): undefined {
  query.unknown.push({ purl: query.purl, version, reason, detail });
  return undefined;
}

function rejectLts(query: WindowQuery, version: string): undefined {
  return reject(
    query,
    version,
    "lts-filtered",
    `Version ${query.purl}@${version} is not designated long-term support by a cited vendor source.`,
  );
}

function suppliedWindows(
  query: WindowQuery,
  explicit: Readonly<Record<string, readonly SupportOptimizerWindow[]>>,
  version: string,
): Interval[] | undefined {
  const label = `${query.purl}@${version}`;
  const raw: unknown = Object.hasOwn(explicit, version) ? explicit[version] : undefined;
  if (raw !== undefined && !Array.isArray(raw)) {
    throw new TypeError(`Component ${query.purl} windows for ${version} must be an array.`);
  }
  const windows = (raw ?? []) as readonly SupportOptimizerWindow[];
  if (windows.length === 0) {
    return reject(query, version, "no-support-window", `No documented support window was supplied for ${label}.`);
  }
  const intervals = windows.map((window) => explicitInterval(window, label));
  const known = intervals.filter((interval): interval is Interval => interval !== undefined);
  if (known.length !== intervals.length) {
    const detail = `A documented support window for ${label} has no known end day.`;
    return reject(query, version, "unknown-end-date", detail);
  }
  return mergeIntervals(known);
}

type ReleaseLine = ReturnType<typeof supportedVersions>["lines"][number];

/** The release line's window, or why the line gives none on `asOf`. */
function lineWindow(query: WindowQuery, line: ReleaseLine, version: string): Interval[] | undefined {
  const label = `Release line ${line.id} for ${query.purl}@${version}`;
  if (line.endDate === null) return reject(query, version, "unknown-end-date", `${label} has no documented end day.`);
  if (line.releaseDate !== undefined && line.releaseDate > query.asOf) {
    const detail = `${label} starts on ${line.releaseDate} after ${query.asOf}.`;
    return reject(query, version, "not-yet-supported", detail);
  }
  if (line.endDate <= query.asOf) {
    const detail = `${label} ended at ${line.endDate} on or before ${query.asOf}.`;
    return reject(query, version, "support-ended", detail);
  }
  return [{ start: line.releaseDate ?? query.asOf, end: line.endDate }];
}

function releaseLineCandidate(query: WindowQuery, version: string, listed: boolean): Candidate | undefined {
  query.lines ??= supportedVersions(query.purl, {
    asOf: query.asOf,
    ...(query.rules !== undefined ? { rules: query.rules } : {}),
  });
  const matches = query.lines.lines.filter((entry) => rangeMatches(entry.vers, version));
  const line = matches.find((entry) => entry.id !== "*") ?? matches[0];
  if (!line) {
    const detail = `No release line covers ${query.purl}@${version} as of ${query.asOf}: ${query.lines.reason}`;
    return reject(query, version, "unknown-release-line", detail);
  }
  const lts = query.ltsSet === undefined ? line.lts === true : listed;
  if (query.ltsOnly && !lts) return rejectLts(query, version);
  return activeCandidate(query, version, lineWindow(query, line, version), lts);
}

/** Keeps a version only when one of its windows covers the evaluation day. */
function activeCandidate(
  query: WindowQuery,
  version: string,
  windows: readonly Interval[] | undefined,
  lts: boolean,
): Candidate | undefined {
  if (windows === undefined) return undefined;
  const { purl, asOf } = query;
  if (activeInterval(windows, asOf)) return { purl, version, windows, lts };
  const hasFuture = windows.some((window) => window.start > asOf);
  const hasPast = windows.some((window) => window.end <= asOf);
  if (hasFuture && !hasPast) {
    const detail = `Documented support for ${purl}@${version} starts after ${asOf}.`;
    return reject(query, version, "not-yet-supported", detail);
  }
  if (!hasFuture && hasPast) {
    const detail = `Documented support for ${purl}@${version} ended on or before ${asOf}.`;
    return reject(query, version, "support-ended", detail);
  }
  const detail = `Documented support windows for ${purl}@${version} do not cover ${asOf}.`;
  return reject(query, version, "no-active-window", detail);
}

export function candidateFor(query: WindowQuery, version: string): Candidate | undefined {
  const listed = query.ltsSet?.has(version) ?? false;
  const designated = query.ltsSet !== undefined || query.explicit !== undefined;
  if (query.ltsOnly && designated && !listed) return rejectLts(query, version);
  if (query.explicit === undefined) return releaseLineCandidate(query, version, listed);
  return activeCandidate(query, version, suppliedWindows(query, query.explicit, version), listed);
}
