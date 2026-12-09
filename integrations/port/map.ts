#!/usr/bin/env node
// Maps an Offing developer-portal export to Port entities.
//
// Reads `offing.portal.v1` JSON on the command line and prints the body of a bulk entity
// upsert for the `offing-service` blueprint. Nothing here uses the network: the CI step that
// calls the Port API does the push, so scans stay local-first.

import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

export const PORT_SCHEMA_VERSION = "offing.portal.v1";
export const PORT_BLUEPRINT = "offing-service";
export const SEVERITIES = ["info", "low", "medium", "high", "critical"];

export interface PortalService {
  path: string;
  severities?: Record<string, unknown>;
  nextEndOfLife?: unknown;
  reportLink?: unknown;
}

export interface PortalCatalog {
  schemaVersion: string;
  services: PortalService[];
}

function assertCatalog(catalog: unknown): asserts catalog is PortalCatalog {
  const candidate = catalog as { schemaVersion?: unknown; services?: unknown } | null | undefined;
  if (candidate?.schemaVersion !== PORT_SCHEMA_VERSION) {
    throw new Error(`expected a ${PORT_SCHEMA_VERSION} export, got ${String(candidate?.schemaVersion)}`);
  }
  if (!Array.isArray(candidate.services)) throw new Error("the export has no services array");
}

/** The last segment of a scanned path: "/repos/api" and "C:\\repos\\api" both give "api". */
export function serviceName(scannedPath: unknown): string {
  const segments = String(scannedPath).split(/[\\/]+/).filter(Boolean);
  return segments.at(-1) ?? String(scannedPath);
}

/**
 * A Port entity identifier derived from the scanned path: lowercase letters, digits, and
 * hyphens, with the Windows drive dropped. "/repos/api" becomes "repos-api". Two paths that
 * collide are rejected, so an upsert cannot silently overwrite another service.
 */
export function portIdentifier(scannedPath: unknown): string {
  const identifier = String(scannedPath)
    .replace(/^[A-Za-z]:/, "")
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, "-")
    .replace(/^-+|-+$/g, "");
  if (identifier === "") throw new Error(`cannot derive a Port identifier from "${scannedPath}"`);
  return identifier;
}

function countOf(service: PortalService, severity: string): number {
  const count = service?.severities?.[severity];
  if (typeof count !== "number") throw new Error(`"${service?.path}" has no ${severity} count`);
  return count;
}

export interface PortEntity {
  identifier: string;
  title: string;
  properties: Record<string, unknown>;
}

/** The body of `POST /v1/blueprints/:blueprint_identifier/entities/bulk?upsert=true`. */
export function toPortEntities(catalog: unknown): { entities: PortEntity[] } {
  assertCatalog(catalog);
  const entities = catalog.services.map((service) => {
    const counts = Object.fromEntries(SEVERITIES.map((severity) => [severity, countOf(service, severity)])) as Record<
      string,
      number
    >;
    const properties = {
      path: service.path,
      ...(service.nextEndOfLife !== undefined ? { next_end_of_life: service.nextEndOfLife } : {}),
      report_link: service.reportLink,
      findings_info: counts["info"],
      findings_low: counts["low"],
      findings_medium: counts["medium"],
      findings_high: counts["high"],
      findings_critical: counts["critical"],
      findings_total: SEVERITIES.reduce((total, severity) => total + (counts[severity] ?? 0), 0),
    };
    return { identifier: portIdentifier(service.path), title: serviceName(service.path), properties };
  });
  entities.sort((left, right) => left.identifier.localeCompare(right.identifier));
  for (let index = 1; index < entities.length; index += 1) {
    if (entities[index]?.identifier === entities[index - 1]?.identifier) {
      throw new Error(
        `two scanned paths map to the Port identifier "${entities[index]?.identifier}"; ` +
          "rename one path or scan it under a distinctive directory name",
      );
    }
  }
  return { entities };
}

function main(args: string[]): number {
  const [file] = args;
  if (file === undefined) {
    process.stderr.write("Usage: node integrations/port/map.ts <offing-portal.json>\n");
    return 2;
  }
  try {
    const catalog = JSON.parse(readFileSync(file, "utf8")) as unknown;
    process.stdout.write(`${JSON.stringify(toPortEntities(catalog), null, 2)}\n`);
    return 0;
  } catch (error) {
    process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
    return 1;
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.exitCode = main(process.argv.slice(2));
}
