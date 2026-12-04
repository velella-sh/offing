import {
  configureActiveData as configureCurrent,
  DataPinError,
  defaultCacheDirectory,
  getActiveDataSync as getCurrent,
  type ActiveData,
  type DataSourceOptions,
} from "@velella/ebb/data-source";
import { dataStatusFrom } from "@velella/ebb/data-status";
import { lookupProduct as lookupCurrent, LookupError } from "@velella/ebb/lookup";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";
import { DataBundleError as LegacyBundleError } from "ebb-legacy/data-bundle";
import { configureActiveData as configureLegacy, getActiveDataSync as getLegacy } from "ebb-legacy/data-source";
import { lookupProduct as lookupLegacy, LookupError as LegacyLookupError } from "ebb-legacy/lookup";

import { withLegacyProvenance } from "./ebb-provenance.js";

export { DataPinError };

let cacheDirectory: string | undefined;
const normalized = new WeakMap<ActiveData, ActiveData>();
const legacySnapshots = new WeakSet<ActiveData>();
const cachedRules = new WeakMap<ActiveData, Promise<RegistryV2Rule[]>>();

export function configureActiveData(options: DataSourceOptions = {}): void {
  cacheDirectory = options.cacheDirectory;
  configureCurrent(options);
  configureLegacy(options);
}

export function rejectedRegistry(message: string): boolean {
  return /registry\/[a-z-]+\.json is not a valid registry: Invalid registry/.test(message);
}

function normalizeLegacy(source: ActiveData): ActiveData {
  const existing = normalized.get(source);
  if (existing) return existing;
  const files = new Map<string, unknown>();
  const readSync = (path: string): unknown => {
    if (!files.has(path)) {
      try {
        files.set(path, withLegacyProvenance(source.readSync(path)));
      } catch (error) {
        if (path !== "registry/infrastructure.json" || !(error instanceof LegacyBundleError)) throw error;
        // The infrastructure registry was optional in the historical bundle format.
        files.set(path, { schemaVersion: "ebb.registry.v2", ecosystem: "infrastructure", rules: [] });
      }
    }
    return files.get(path);
  };
  const data = { info: source.info, readSync, read: (path: string) => Promise.resolve().then(() => readSync(path)) };
  normalized.set(source, data);
  legacySnapshots.add(data);
  return data;
}

function legacyData(): ActiveData | undefined {
  try {
    const source = getLegacy();
    if (source.info.source !== "bundled") return normalizeLegacy(source);
  } catch {
    // The current reader owns the error when neither reader accepts the original bundle.
  }
  return undefined;
}

export function getActiveDataSync(): ActiveData {
  let current: ActiveData;
  try {
    current = getCurrent();
  } catch (error) {
    if (error instanceof DataPinError && rejectedRegistry(error.message)) {
      const legacy = legacyData();
      if (legacy) return legacy;
    }
    throw error;
  }
  if (current.info.source === "bundled" && current.info.warnings.some(rejectedRegistry)) {
    const legacy = legacyData();
    if (legacy?.info.createdAt && legacy.info.createdAt.slice(0, 10) > current.info.reviewedThrough) return legacy;
  }
  return current;
}

export function getActiveData(): Promise<ActiveData> {
  return Promise.resolve().then(getActiveDataSync);
}

export async function loadDataFile(path: string): Promise<unknown> {
  return (await getActiveData()).readSync(path);
}

export async function getDataStatus(now?: Date) {
  return dataStatusFrom(await getActiveData(), now, cacheDirectory ?? defaultCacheDirectory());
}

export async function bundledRules(): Promise<RegistryV2Rule[]> {
  const data = getActiveDataSync();
  const existing = cachedRules.get(data);
  if (existing) return existing;
  const loaded = Promise.all(
    ["github-actions", "nodejs", "npm", "python"].map(
      async (name) => validateRegistryV2(await data.read(`registry/${name}.json`)).rules,
    ),
  ).then((rules) => rules.flat());
  cachedRules.set(data, loaded);
  return loaded;
}

export async function lookupProduct(name: string, version?: string) {
  if (!legacySnapshots.has(getActiveDataSync())) return lookupCurrent(name, version);
  try {
    return await lookupLegacy(name, version);
  } catch (error) {
    if (error instanceof LegacyLookupError) throw new LookupError(error.message);
    throw error;
  }
}
