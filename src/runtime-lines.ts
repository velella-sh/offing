import { supportedVersions } from "@velella/ebb";
import type { ReleaseLineStatus } from "@velella/ebb";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";

import { loadDataFile } from "./ebb-data.js";

export type RuntimeScheduleKey = "node" | "python" | "container-node";

export interface RuntimeLine {
  /** The release line without Ebb's semver suffix, such as `24` or `3.12`. */
  line: string;
  vers: string;
  start?: string;
  end?: string;
  lts?: true;
  status: ReleaseLineStatus;
  ruleId: string;
}

export interface RuntimeSchedule {
  lines: RuntimeLine[];
  recommended?: string;
}

interface ScheduleDefinition {
  registry: string;
  purl: string;
  prefix: string;
  gaps: "node" | "python";
}

const DEFINITIONS: Record<RuntimeScheduleKey, ScheduleDefinition> = {
  node: { registry: "registry/nodejs.json", purl: "pkg:generic/nodejs", prefix: "nodejs.runtime.", gaps: "node" },
  python: {
    registry: "registry/python.json",
    purl: "pkg:generic/python",
    prefix: "python.runtime.",
    gaps: "python",
  },
  "container-node": {
    registry: "registry/container.json",
    purl: "pkg:docker/library/node",
    prefix: "container.node.",
    gaps: "node",
  },
};

// Ebb's registry still lacks start dates for Node.js 26 and 27 and for every Python runtime line
// (velella-sh/ebb#2121). Keep only those missing values here until Ebb publishes them.
const RELEASE_DATE_GAPS: Record<ScheduleDefinition["gaps"], Readonly<Record<string, string>>> = {
  node: {
    "26": "2026-05-05",
    "27": "2027-04-22",
  },
  python: {
    "3.10": "2021-10-04",
    "3.11": "2022-10-24",
    "3.12": "2023-10-02",
    "3.13": "2024-10-07",
    "3.14": "2025-10-07",
    "3.15": "2026-10-09",
    "3.16": "2027-10-06",
  },
};

export function lineLabel(id: string): string {
  return id.endsWith(".x") ? id.slice(0, -2) : id;
}

function fallbackStart(gaps: ScheduleDefinition["gaps"], line: string): string | undefined {
  return RELEASE_DATE_GAPS[gaps][line];
}

function ruleLine(definition: ScheduleDefinition, rule: RegistryV2Rule): string | undefined {
  if (definition.gaps === "node") {
    const bounded = /^vers:semver\/>=(\d+)\.0\.0\|<(\d+)\.0\.0$/.exec(rule.vers);
    if (bounded) return bounded[1];
    const below = /^vers:semver\/<(\d+)\.0\.0$/.exec(rule.vers);
    return below ? String(Number(below[1]) - 1) : undefined;
  }
  const bounded = /^vers:pypi\/>=(\d+\.\d+)(?:\.\d+)?\|<(\d+\.\d+)/.exec(rule.vers);
  if (bounded) return bounded[1];
  const below = /^vers:pypi\/<(\d+)\.(\d+)/.exec(rule.vers);
  if (!below) return undefined;
  const minor = Number(below[2]) - 1;
  return minor < 0 ? undefined : `${below[1]}.${minor}`;
}

function ruleStart(definition: ScheduleDefinition, rule: RegistryV2Rule): string | undefined {
  if (rule.releaseDate) return rule.releaseDate;
  const line = ruleLine(definition, rule) ?? rule.id.match(/eol-(\d+(?:\.\d+)?)/)?.[1];
  return line ? fallbackStart(definition.gaps, lineLabel(line)) : undefined;
}

/**
 * Release lines and Ebb's pick-version recommendation for a runtime on `asOf`. Ebb filters rules by when they were
 * observed; Offing evaluates current bundled rules on the requested historical date, as its CLI promises, and leaves
 * out lines that had not started yet. Reads no network.
 */
export async function runtimeSchedule(key: RuntimeScheduleKey, asOf: string): Promise<RuntimeSchedule> {
  const definition = DEFINITIONS[key];
  const registry = validateRegistryV2(await loadDataFile(definition.registry));
  const rules = registry.rules
    .filter((rule) => rule.id.startsWith(definition.prefix))
    .flatMap((rule) => {
      const start = ruleStart(definition, rule);
      if (start && start > asOf) return [];
      return [{ ...rule, provenance: { ...rule.provenance, observedAt: "1970-01-01" } }];
    });
  const result = supportedVersions(definition.purl, { asOf, rules });
  const lines = result.lines.map((line) => {
    const lineName = lineLabel(line.id);
    const start = line.releaseDate ?? fallbackStart(definition.gaps, lineName);
    return {
      line: lineName,
      vers: line.vers,
      ...(start === undefined ? {} : { start }),
      ...(line.endDate === null ? {} : { end: line.endDate }),
      ...(line.lts ? { lts: true as const } : {}),
      status: line.status,
      ruleId: line.ruleId,
    };
  });
  const recommended = result.recommendation ? lineLabel(result.recommendation.lineId) : undefined;
  return { lines, ...(recommended === undefined ? {} : { recommended }) };
}

/** Release date Offing knows for a line, preferring Ebb's recorded value or the gap fallback. */
export function releaseStart(key: RuntimeScheduleKey, line: string, known?: string): string | undefined {
  return known ?? fallbackStart(DEFINITIONS[key].gaps, line);
}

export function lineSupported(line: RuntimeLine, day: string): boolean {
  return (line.start === undefined || line.start <= day) && line.end !== undefined && day < line.end;
}

const LIFECYCLE_REGISTRIES: Record<string, { registry: string; purl: string; prefix: string }> = {
  nodejs: { registry: "registry/nodejs.json", purl: "pkg:generic/nodejs", prefix: "nodejs.runtime." },
  python: { registry: "registry/python.json", purl: "pkg:generic/python", prefix: "python.runtime." },
  go: { registry: "registry/go.json", purl: "pkg:generic/go", prefix: "go.runtime." },
  java: { registry: "registry/java.json", purl: "pkg:generic/java", prefix: "java.jdk." },
  dotnet: { registry: "registry/dotnet.json", purl: "pkg:generic/dotnet", prefix: "dotnet.runtime." },
  ruby: { registry: "registry/ruby.json", purl: "pkg:generic/ruby", prefix: "ruby.runtime." },
  php: { registry: "registry/php.json", purl: "pkg:generic/php", prefix: "php.runtime." },
  dart: { registry: "registry/dart.json", purl: "pkg:generic/dart", prefix: "dart.sdk." },
};

/**
 * Asks Ebb's pick-version whether the rule's line ends inside its built-in minimum horizon on `asOf`: a rule that
 * Ebb cannot recommend for itself without other rules competing is within the horizon. Undefined when the registry
 * has no matching line rule.
 */
export async function withinPickHorizon(runtime: string, ruleId: string, asOf: string): Promise<boolean | undefined> {
  const definition = LIFECYCLE_REGISTRIES[runtime];
  if (!definition) return undefined;
  const registry = validateRegistryV2(await loadDataFile(definition.registry));
  const rules = registry.rules
    .filter((rule) => rule.id === ruleId)
    .map((rule) => ({ ...rule, provenance: { ...rule.provenance, observedAt: "1970-01-01" } }));
  if (rules.length === 0) return undefined;
  const result = supportedVersions(definition.purl, { asOf, rules });
  if (result.lines.length === 0) return undefined;
  return result.recommendation === null;
}
