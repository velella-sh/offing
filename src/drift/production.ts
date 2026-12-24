/**
 * Production drift: what an inventory export says is running, beside what the repository says it deploys. A service is
 * paired with a repository value only by name; anything less certain is `unknown` with the reason, never guessed.
 * Reads the named exports and repository files only: no network, no commands.
 */
import { readFile, stat } from "node:fs/promises";

import { inventoryImporters, parseExport, runInventory } from "../inventory/index.js";
import type { InventoryItem, InventoryResult } from "../inventory/types.js";
import { OffingError } from "../offing-error.js";
import { imageTag, repositoryClaims, type Claim } from "./production-claims.js";
import { analyzeDrift } from "./index.js";
import type { DriftReport } from "./types.js";

export interface ProductionService {
  service: string;
  /** The runtime, `kubernetes`, or image repository compared; the lifecycle PURL when nothing is compared. */
  subject: string;
  status: "match" | "behind" | "ahead" | "unknown";
  code: string | null;
  running: string | null;
  /** How far production is from the code, at the first part that differs. */
  gap: { unit: "major" | "minor" | "patch"; distance: number } | null;
  /** Where the repository states the code version. */
  evidence: { path: string; line: number; source: string }[];
  /** Where the export states the running version. */
  inventory: { file: string; pointer: string; importer: string };
  /** The lifecycle check of the running version. */
  lifecycle: { status: string; rules: string[] };
  reason?: string;
}

export interface ProductionDriftReport {
  schemaVersion: "offing.production-drift.v1";
  services: ProductionService[];
  unrecognized: string[];
}

const MAXIMUM_EXPORT_BYTES = 16 * 1024 * 1024;

const LAMBDA_RUNTIMES: readonly [RegExp, string, (match: RegExpExecArray) => string][] = [
  [/^nodejs(\d+)(?:\.x)?$/, "nodejs", (match) => `${match[1]}`],
  [/^python(\d+\.\d+)$/, "python", (match) => `${match[1]}`],
  [/^java(\d+)(?:\.al2)?$/, "java", (match) => `${match[1]}`],
  [/^dotnet(\d+)$/, "dotnet", (match) => `${match[1]}.0`],
  [/^dotnetcore(\d+\.\d+)$/, "dotnet", (match) => `${match[1]}`],
  [/^ruby(\d+\.\d+)$/, "ruby", (match) => `${match[1]}`],
];

function lambdaRuntime(value: string): { runtime: string; release: string } | undefined {
  for (const [pattern, runtime, release] of LAMBDA_RUNTIMES) {
    const match = pattern.exec(value);
    if (match) return { runtime, release: release(match) };
  }
  return undefined;
}

const PLAIN_VERSION = /^v?(\d+(?:\.\d+){0,2})(?:-.*)?$/;

/** Compares at the precision both sides state, so `22` and `22.3.1` agree. */
function compare(code: string, running: string): Pick<ProductionService, "status" | "gap"> {
  const units = ["major", "minor", "patch"] as const;
  const left = code.split(".").map(Number);
  const right = running.split(".").map(Number);
  for (const [index, unit] of units.entries()) {
    const [a, b] = [left[index], right[index]];
    if (a === undefined || b === undefined) break;
    if (a !== b) return { status: b < a ? "behind" : "ahead", gap: { unit, distance: Math.abs(a - b) } };
  }
  return { status: "match", gap: null };
}

/** The repository side of one service: the single version it states, or why there is not one. */
type CodeSide =
  { code: string; evidence: ProductionService["evidence"] } | { reason: string; evidence: Claim["evidence"][] };

function single(values: { value: string | undefined; evidence: Claim["evidence"] }[]): CodeSide {
  const evidence = values.map((entry) => entry.evidence);
  const distinct = [...new Set(values.map((entry) => entry.value))];
  const [code] = distinct;
  if (distinct.length > 1) return { reason: "The repository states different versions for this name.", evidence };
  if (code === undefined)
    return { reason: "The repository states this version in a form Offing does not resolve.", evidence };
  return { code, evidence };
}

/** The runtime pins in the one directory named after the function. */
function directoryPins(service: string, runtime: string, drift: DriftReport): CodeSide {
  const pins = (drift.runtimes.find((entry) => entry.runtime === runtime)?.pins ?? []).filter(
    (pin) => pin.kind === "pin",
  );
  const directories = new Set<string>();
  const named = pins.filter((pin) => {
    const parts = pin.path.split("/").slice(0, -1);
    const index = parts.lastIndexOf(service);
    if (index >= 0) directories.add(parts.slice(0, index + 1).join("/"));
    return index >= 0;
  });
  if (named.length === 0) return { reason: "No repository source names this service.", evidence: [] };
  const found = single(
    named.map(({ release, path, line, source }) => ({ value: release, evidence: { path, line, source } })),
  );
  return directories.size === 1
    ? found
    : { reason: "More than one directory is named after this service.", evidence: found.evidence };
}

interface Pairing {
  subject: string;
  running: string | null;
  side: CodeSide;
}

function unpaired(subject: string, running: string | null, reason: string): Pairing {
  return { subject, running, side: { reason, evidence: [] } };
}

function lambdaPairing(item: InventoryItem, claims: readonly Claim[], drift: DriftReport): Pairing {
  const live = lambdaRuntime(item.version ?? "");
  if (!live) return unpaired(item.purl, item.version ?? null, "This Lambda runtime names no language version.");
  const declared = claims.filter((claim) => claim.subject === "lambda" && claim.name === item.resource);
  if (declared.length === 0)
    return { subject: live.runtime, running: live.release, side: directoryPins(item.resource, live.runtime, drift) };
  const values = declared.map(({ value, evidence }) => {
    const code = value === undefined ? undefined : lambdaRuntime(value);
    return { value: code?.runtime === live.runtime ? code.release : value, evidence };
  });
  const side = single(values);
  if ("code" in side && !/^\d+(?:\.\d+)?$/.test(side.code))
    return unpaired(live.runtime, live.release, `The repository declares "${side.code}", which is another runtime.`);
  return { subject: live.runtime, running: live.release, side };
}

function eksPairing(item: InventoryItem, claims: readonly Claim[]): Pairing {
  const running = item.version ?? null;
  if (!item.pointer.endsWith("/cluster/version"))
    return unpaired("kubernetes", running, "Only the cluster version is compared, not node groups.");
  const declared = claims.filter((claim) => claim.subject === "eks" && claim.name === item.resource);
  const side = declared.length
    ? single(declared.map(({ value, evidence }) => ({ value, evidence })))
    : { reason: "No Terraform source declares a cluster with this name.", evidence: [] };
  return { subject: "kubernetes", running, side };
}

/** A claim without a namespace applies to the workload of that kind and name in any namespace. */
function sameWorkload(claimed: string, running: string): boolean {
  return claimed === running || claimed === running.replace(/^[^/]+/, "cluster");
}

function workloadPairing(item: InventoryItem, claims: readonly Claim[], document: unknown): Pairing {
  const subject = item.purl.slice("pkg:docker/".length);
  const running = PLAIN_VERSION.exec(imageTag(document, item.pointer) ?? "")?.[1] ?? null;
  if (running === null) return unpaired(subject, null, "The running image tag names no version.");
  const declared = claims.filter((claim) => claim.subject === subject && sameWorkload(claim.name, item.resource));
  if (declared.length === 0) return unpaired(subject, running, "No manifest declares this workload with this image.");
  const side = single(
    declared.map(({ value, evidence }) => ({ value: PLAIN_VERSION.exec(value ?? "")?.[1], evidence })),
  );
  return { subject, running, side };
}

function pairing(item: InventoryItem, claims: readonly Claim[], drift: DriftReport, document: unknown): Pairing {
  if (item.importer === "aws-lambda") return lambdaPairing(item, claims, drift);
  if (item.importer === "aws-eks") return eksPairing(item, claims);
  if (item.importer === "k8s-workloads" && item.purl.startsWith("pkg:docker/"))
    return workloadPairing(item, claims, document);
  return unpaired(item.purl, item.version ?? null, "Offing does not compare this export with repository sources.");
}

/** Resource names come from an untrusted export: no control or format characters, and a bounded length. */
function clean(text: string): string {
  return text.replace(/\p{C}/gu, "?").slice(0, 256);
}

function serviceOf(result: InventoryResult, { subject, running, side }: Pairing): ProductionService {
  const { item, check } = result;
  const compared = "code" in side && running !== null ? compare(side.code, running) : undefined;
  return {
    service: clean(item.resource),
    subject: clean(subject),
    status: compared?.status ?? "unknown",
    code: "code" in side ? side.code : null,
    running: running === null ? null : clean(running),
    gap: compared?.gap ?? null,
    evidence: side.evidence,
    inventory: { file: item.file, pointer: item.pointer, importer: item.importer },
    lifecycle: { status: check.status, rules: check.findings.map((finding) => finding.ruleId) },
    ...("reason" in side ? { reason: side.reason } : {}),
  };
}

async function readExport(file: string): Promise<unknown> {
  const info = await stat(file).catch(() => undefined);
  if (!info?.isFile()) throw new OffingError("invalid-argument", `${file} could not be read.`);
  if (info.size > MAXIMUM_EXPORT_BYTES) throw new OffingError("invalid-argument", `${file} is larger than 16 MiB.`);
  return parseExport(await readFile(file, "utf8"));
}

/** A workload also has an item for its `apiVersion`; it stands for the workload only when nothing else does. */
function comparable(results: readonly InventoryResult[]): InventoryResult[] {
  const key = ({ item }: InventoryResult) => `${item.file}\u0000${item.resource}`;
  const isApi = ({ item }: InventoryResult) => item.pointer.endsWith("/apiVersion");
  const versioned = new Set(results.filter((result) => !isApi(result)).map(key));
  return results.filter((result) => !isApi(result) || !versioned.has(key(result)));
}

/** Pairs every service the exports name with what the repository under `root` says about it. Deterministic. */
export async function productionDrift(root: string, inventory: readonly string[]): Promise<ProductionDriftReport> {
  const documents = new Map<string, unknown>();
  for (const file of inventory) documents.set(file, await readExport(file));
  const report = await runInventory([...documents.keys()], inventoryImporters);
  const [claims, drift] = await Promise.all([repositoryClaims(root), analyzeDrift(root)]);
  const services = comparable(report.results).map((result) => {
    const { item } = result;
    if (item.pointer.endsWith("/apiVersion")) {
      const reason = "The export names no image version Offing reads for this workload.";
      return serviceOf(result, unpaired(item.purl, null, reason));
    }
    return serviceOf(result, pairing(item, claims, drift, documents.get(item.file)));
  });
  services.sort((a, b) => a.service.localeCompare(b.service) || a.subject.localeCompare(b.subject));
  return { schemaVersion: "offing.production-drift.v1", services, unrecognized: report.unrecognized };
}

function line(entry: ProductionService): string {
  const where = entry.evidence.map(({ path, line: number }) => `${path}:${number}`).join(", ");
  const gap = entry.gap ? ` by ${entry.gap.distance} ${entry.gap.unit}` : "";
  const detail = entry.reason ? `unknown: ${entry.reason}` : `${entry.status}${gap}`;
  const lifecycle = entry.lifecycle.status === "affected" ? `  [${entry.lifecycle.rules.join(",")}]` : "";
  const suffix = where ? `  (${where})` : "";
  return `${entry.service}  ${entry.subject}  code ${entry.code ?? "?"}  running ${entry.running ?? "?"}  ${detail}${lifecycle}${suffix}`;
}

export function renderProductionDrift(report: ProductionDriftReport): string {
  const lines = report.services.map(line);
  if (lines.length === 0) lines.push("No services found in the inventory.");
  for (const file of report.unrecognized) lines.push(`Unrecognized file: ${file}`);
  return lines.join("\n");
}
