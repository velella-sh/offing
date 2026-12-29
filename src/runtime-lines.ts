import { supportedVersions } from "@velella/ebb";
import type { ReleaseLineStatus } from "@velella/ebb";
import { validateRegistryV2 } from "@velella/ebb/registry";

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
}

const DEFINITIONS: Record<RuntimeScheduleKey, ScheduleDefinition> = {
  node: { registry: "registry/nodejs.json", purl: "pkg:generic/nodejs", prefix: "nodejs.runtime." },
  python: {
    registry: "registry/python.json",
    purl: "pkg:generic/python",
    prefix: "python.runtime.",
  },
  "container-node": {
    registry: "registry/container.json",
    purl: "pkg:docker/library/node",
    prefix: "container.node.",
  },
};

export function lineLabel(id: string): string {
  return id.endsWith(".x") ? id.slice(0, -2) : id;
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
    .filter((rule) => rule.releaseDate === undefined || rule.releaseDate <= asOf)
    .map((rule) => ({ ...rule, provenance: { ...rule.provenance, observedAt: "1970-01-01" } }));
  const result = supportedVersions(definition.purl, { asOf, rules });
  const lines = result.lines.map((line) => {
    return {
      line: lineLabel(line.id),
      vers: line.vers,
      ...(line.releaseDate === undefined ? {} : { start: line.releaseDate }),
      ...(line.endDate === null ? {} : { end: line.endDate }),
      ...(line.lts ? { lts: true as const } : {}),
      status: line.status,
      ruleId: line.ruleId,
    };
  });
  const recommended = result.recommendation ? lineLabel(result.recommendation.lineId) : undefined;
  return { lines, ...(recommended === undefined ? {} : { recommended }) };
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
