import type { Dirent } from "node:fs";
import { readFile, readdir } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

import type { EvidenceSource, Severity } from "./domain.js";
import { LifecycleDocumentError, readCle } from "@velella/ebb/cle";
import { readOpenEox } from "@velella/ebb/openeox";
import { relativePosix } from "./paths.js";
import { purlIdentity, PurlError } from "@velella/ebb/purl";
import { DETECTOR_API_VERSION } from "./sdk.js";
import type { Detector, DetectorContext, DetectorFinding, DetectorInputs } from "./sdk.js";

/** File name Offing looks for at the root of an installed package. */
export const CLE_FILE_NAME = "cle.json";
const OPENEOX_FILE_NAME = "openeox.json";

const REPORTABLE = new Set(["endOfSupport", "endOfLife", "endOfDevelopment", "endOfDistribution"] as const);
type ReportableType = "endOfSupport" | "endOfLife" | "endOfDevelopment" | "endOfDistribution";

const REACHED_SEVERITY: Record<ReportableType, Severity> = {
  endOfLife: "high",
  endOfDistribution: "high",
  endOfSupport: "medium",
  endOfDevelopment: "medium",
};

const TITLE: Record<ReportableType, string> = {
  endOfLife: "End of life",
  endOfDistribution: "End of distribution",
  endOfSupport: "End of support",
  endOfDevelopment: "End of development",
};

const SKIPPED_NODE_MODULES = new Set([".bin", ".cache"]);

interface CleEventRecord {
  id: number;
  type: ReportableType;
  effective: string;
  description: string;
  references: string[];
}

export interface CleIngestOptions {
  /**
   * ISO-8601 scan time used to decide scheduled vs reached severity (decision 0010).
   * Callers must pass the same timestamp the scan uses; do not read the clock here.
   */
  readonly scannedAt: string;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isNonEmptyString(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0;
}

function deadlineOf(effective: string): string | undefined {
  const match = /^(\d{4}-\d{2}-\d{2})/.exec(effective);
  return match?.[1];
}

/** True when the event's effective time is still in the future relative to the scan timestamp. */
function isScheduled(effective: string, scannedAt: string): boolean {
  const effectiveMs = Date.parse(effective);
  const scannedMs = Date.parse(scannedAt);
  if (!Number.isFinite(effectiveMs) || !Number.isFinite(scannedMs)) return false;
  return effectiveMs > scannedMs;
}

function packagePurl(name: string): string | undefined {
  if (!name || name.startsWith(".") || name.includes("\\") || name.includes("..")) return undefined;
  try {
    if (name.startsWith("@")) {
      const slash = name.indexOf("/");
      if (slash <= 1 || slash === name.length - 1) return undefined;
      return purlIdentity(`pkg:npm/${name.slice(1, slash)}/${name.slice(slash + 1)}`);
    }
    return purlIdentity(`pkg:npm/${name}`);
  } catch (error) {
    if (error instanceof PurlError) return undefined;
    throw error;
  }
}

function sourcesFor(clePath: string, event: CleEventRecord): EvidenceSource[] {
  const sources: EvidenceSource[] = [{ title: "Maintainer CLE declaration", url: pathToFileURL(clePath).href }];
  for (const reference of event.references) {
    if (/^https?:\/\//i.test(reference)) sources.push({ title: "CLE event reference", url: reference });
  }
  return sources;
}

function ruleIdFor(packageIdentity: string, event: CleEventRecord): string {
  const slug = packageIdentity
    .replace(/^pkg:/, "")
    .replace(/[^a-zA-Z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
  return `cle.${event.type}.${slug}.${event.id}`;
}

function findingFor(
  root: string,
  clePath: string,
  packageIdentity: string,
  version: string,
  event: CleEventRecord,
  scannedAt: string,
): DetectorFinding {
  const { type } = event;
  const path = relativePosix(root, clePath);
  const deadline = deadlineOf(event.effective);
  const scheduled = isScheduled(event.effective, scannedAt);
  const title = scheduled ? `${TITLE[type]} scheduled (maintainer CLE)` : `${TITLE[type]} (maintainer CLE)`;
  const detail =
    event.description.trim() || `${packageIdentity}@${version} matches a maintainer-declared ${type} event.`;
  const when = deadline ? (scheduled ? ` Scheduled for ${deadline}.` : ` Effective ${deadline}.`) : "";
  const ruleId = ruleIdFor(packageIdentity, event);
  return {
    id: `${ruleId}:${path}:1`,
    ruleId,
    title,
    summary: `${detail}${when}`,
    severity: scheduled ? "low" : REACHED_SEVERITY[type],
    location: { path, line: 1 },
    ...(deadline ? { deadline } : {}),
    sources: sourcesFor(clePath, event),
  };
}

async function readJson(path: string): Promise<unknown | undefined> {
  try {
    return JSON.parse(await readFile(path, "utf8"));
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
    if (error instanceof SyntaxError) return undefined;
    throw error;
  }
}

/**
 * Installed packages that ship a parseable CLE document next to package.json.
 * Reads `cle.json` first so ordinary packages cost one failed read; only then opens package.json.
 */
async function clePackages(root: string): Promise<string[]> {
  const found: string[] = [];
  await walkNodeModules(join(root, "node_modules"), found);
  return found.sort((left, right) => left.localeCompare(right));
}

/** Directory entries in name order; an unreadable directory has none. */
async function readSortedEntries(directory: string): Promise<Dirent[]> {
  try {
    return (await readdir(directory, { withFileTypes: true })).sort((left, right) =>
      left.name.localeCompare(right.name),
    );
  } catch {
    return [];
  }
}

async function walkNodeModules(directory: string, found: string[]): Promise<void> {
  for (const entry of await readSortedEntries(directory)) {
    if (entry.isSymbolicLink() || SKIPPED_NODE_MODULES.has(entry.name) || !entry.isDirectory()) continue;
    const path = join(directory, entry.name);
    if (entry.name === ".pnpm") {
      for (const store of await readSortedEntries(path)) {
        if (store.isSymbolicLink() || !store.isDirectory()) continue;
        await walkNodeModules(join(path, store.name, "node_modules"), found);
      }
    } else if (entry.name.startsWith("@")) {
      for (const child of await readSortedEntries(path)) {
        if (child.isSymbolicLink() || !child.isDirectory()) continue;
        await considerPackage(join(path, child.name), found);
      }
    } else {
      await considerPackage(path, found);
    }
  }
}

async function considerPackage(directory: string, found: string[]): Promise<void> {
  found.push(directory);
  await walkNodeModules(join(directory, "node_modules"), found);
}

// Ebb requires an HTTPS evidence URL. The adapter emits the actual local file URL instead.
const LOCAL_DOCUMENT_SOURCE = "https://velella.sh/offing/";

function reportableType(value: unknown): value is ReportableType {
  return REPORTABLE.has(value as ReportableType);
}

function eventId(event: Record<string, unknown>): number {
  return typeof event.id === "number" ? event.id : 0;
}

export function matchingCleEvents(document: unknown, purl: string, version: string, asOf: string): CleEventRecord[] {
  if (!isRecord(document) || !Array.isArray(document.events) || !document.events.every(isRecord)) return [];
  // Project dated legacy event types into Ebb's matchable CLE shape. Offing still reports the original
  // type, exact effective timestamp, description and references, including scheduled support events.
  const events = document.events
    .filter(({ type, versions }) => type === "withdrawn" || (reportableType(type) && versions !== undefined))
    .sort((left, right) => eventId(right) - eventId(left));
  if (events.length === 0) return [];
  const matchingDocument = {
    $schema: document.$schema,
    identifier: document.identifier,
    updatedAt: document.updatedAt,
    events: events.map(({ id, type, effective, published, versions, eventId }) =>
      type === "withdrawn"
        ? { id, type, effective, published, eventId }
        : { id, type: "endOfLife", effective, published, versions },
    ),
  };
  let read: ReturnType<typeof readCle>;
  try {
    read = readCle(matchingDocument, { source: LOCAL_DOCUMENT_SOURCE, asOf });
  } catch (error) {
    if (error instanceof LifecycleDocumentError) return [];
    throw error;
  }
  const matches = read.check(purl, version).matches;
  const pointers = new Set(matches.flatMap(({ sources }) => sources.map(({ pointer }) => pointer)));
  return events.flatMap(({ id, effective, type, description, references }, index) => {
    if (!pointers.has(`/events/${index}/effective`)) return [];
    if (typeof id !== "number" || typeof effective !== "string" || !reportableType(type)) return [];
    return [
      {
        id,
        effective,
        type,
        description: typeof description === "string" ? description : "",
        references: Array.isArray(references) ? references.filter(isNonEmptyString) : [],
      },
    ];
  });
}

function openEoxFindings(
  input: unknown,
  root: string,
  file: string,
  purl: string,
  version: string,
  asOf: string,
): DetectorFinding[] {
  const read = readOpenEox(input, { source: LOCAL_DOCUMENT_SOURCE, asOf });
  const path = relativePosix(root, file);
  const matched = new Set(read.check(purl, version).matches.map(({ ruleId }) => ruleId));
  return read.rules
    .filter(({ id }) => matched.has(id))
    .map(({ id, title, summary, severity, deadline, sources }) => ({
      id: `${id}:${path}:1`,
      ruleId: id,
      title,
      summary,
      severity,
      ...(deadline === undefined ? {} : { deadline }),
      location: { path, line: 1 },
      sources: sources.map((source) => ({ ...source, url: pathToFileURL(file).href })),
    }));
}

async function packageFindings(root: string, directory: string, scannedAt: string): Promise<DetectorFinding[]> {
  const clePath = join(directory, CLE_FILE_NAME);
  const openEoxPath = join(directory, OPENEOX_FILE_NAME);
  const cle = await readJson(clePath);
  const openEox = await readJson(openEoxPath);
  if (cle === undefined && openEox === undefined) return [];
  const manifest = await readJson(join(directory, "package.json"));
  if (!isRecord(manifest) || !isNonEmptyString(manifest.name) || !isNonEmptyString(manifest.version)) return [];
  const { version } = manifest;
  const purl = packagePurl(manifest.name);
  if (!purl) return [];

  const findings: DetectorFinding[] = [];
  const asOf = scannedAt.slice(0, 10);
  for (const event of matchingCleEvents(cle, purl, version, asOf)) {
    findings.push(findingFor(root, clePath, purl, version, event, scannedAt));
  }
  if (openEox !== undefined) {
    try {
      findings.push(...openEoxFindings(openEox, root, openEoxPath, purl, version, asOf));
    } catch (error) {
      if (!(error instanceof LifecycleDocumentError)) throw error;
    }
  }
  return findings;
}

/** Findings from offline lifecycle documents shipped inside installed packages. */
export async function ingestCle(root: string, options: CleIngestOptions): Promise<DetectorFinding[]> {
  const findings: DetectorFinding[] = [];
  for (const directory of await clePackages(root))
    findings.push(...(await packageFindings(root, directory, options.scannedAt)));
  return findings.sort((left, right) => left.id.localeCompare(right.id));
}

/** Reads CLE documents from installed packages during a repository scan. */
export class CleIngestDetector implements Detector {
  readonly apiVersion = DETECTOR_API_VERSION;
  readonly id = "cle";
  readonly inputs: DetectorInputs = {
    fileNames: [CLE_FILE_NAME, OPENEOX_FILE_NAME, "package.json"],
    directories: ["node_modules"],
  };

  async scan(context: DetectorContext): Promise<readonly DetectorFinding[]> {
    // The engine always passes scannedAt. Harnesses that call scan({ root }) omit it; without a
    // timestamp every matching event is treated as reached so we never read the clock here.
    return ingestCle(context.root, { scannedAt: context.scannedAt ?? "9999-12-31T23:59:59.999Z" });
  }
}

export const cleDetector = new CleIngestDetector();
