import {
  configureActiveData as configureCurrent,
  DataPinError,
  defaultCacheDirectory,
  getActiveDataSync as getCurrent,
  type ActiveData,
  type DataSourceOptions,
} from "@velella/ebb/data-source";
import { detectorIdentity } from "./runtime-identity.js";
import { dataStatusFrom } from "@velella/ebb/data-status";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";

import { withLegacyProvenance } from "./ebb-provenance.js";

export { DataPinError };

let dataOptions: DataSourceOptions = {};
let legacySnapshot: Promise<ActiveData | undefined> | undefined;
const legacySnapshots = new WeakSet<ActiveData>();
const cachedRules = new WeakMap<ActiveData, Promise<RegistryV2Rule[]>>();

export function configureActiveData(options: DataSourceOptions = {}): void {
  dataOptions = options;
  legacySnapshot = undefined;
  configureCurrent(options);
}

export function rejectedRegistry(message: string): boolean {
  return /registry\/[a-z-]+\.json is not a valid registry: Invalid registry/.test(message);
}

function normalizeLegacy(
  source: ActiveData,
  bundleError: typeof import("ebb-legacy/data-bundle").DataBundleError,
): ActiveData {
  const files = new Map<string, unknown>();
  const readSync = (path: string): unknown => {
    if (!files.has(path)) {
      try {
        files.set(path, withLegacyProvenance(source.readSync(path)));
      } catch (error) {
        if (path !== "registry/infrastructure.json" || !(error instanceof bundleError)) throw error;
        // The infrastructure registry was optional in the historical bundle format.
        files.set(path, { schemaVersion: "ebb.registry.v2", ecosystem: "infrastructure", rules: [] });
      }
    }
    return files.get(path);
  };
  const data = { info: source.info, readSync, read: (path: string) => Promise.resolve().then(() => readSync(path)) };
  legacySnapshots.add(data);
  return data;
}

async function readLegacyData(options: DataSourceOptions): Promise<ActiveData | undefined> {
  try {
    const [legacy, { DataBundleError }] = await Promise.all([
      import("ebb-legacy/data-source"),
      import("ebb-legacy/data-bundle"),
    ]);
    legacy.configureActiveData(options);
    const source = legacy.getActiveDataSync();
    if (source.info.source !== "bundled") return normalizeLegacy(source, DataBundleError);
  } catch {
    // The current reader owns the error when neither reader accepts the original bundle.
  }
  return undefined;
}

function legacyData(): Promise<ActiveData | undefined> {
  legacySnapshot ??= readLegacyData(dataOptions);
  return legacySnapshot;
}

export async function getActiveData(): Promise<ActiveData> {
  let current: ActiveData;
  try {
    current = getCurrent();
  } catch (error) {
    if (error instanceof DataPinError && rejectedRegistry(error.message)) {
      const legacy = await legacyData();
      if (legacy) return legacy;
    }
    throw error;
  }
  if (current.info.source === "bundled" && current.info.warnings.some(rejectedRegistry)) {
    const legacy = await legacyData();
    if (legacy?.info.createdAt && legacy.info.createdAt.slice(0, 10) > current.info.reviewedThrough) return legacy;
  }
  return current;
}

const detectorRegistries = new WeakMap<object, unknown>();

export async function loadDataFile(path: string): Promise<unknown> {
  const value = (await getActiveData()).readSync(path);
  if (!value || typeof value !== "object" || !("schemaVersion" in value) || value.schemaVersion !== "ebb.registry.v2")
    return value;
  const cached = detectorRegistries.get(value);
  if (cached) return cached;
  const registry = validateRegistryV2(value);
  const rules = registry.rules.map((rule) =>
    detectorIdentity(rule.purl) !== rule.purl ? { ...rule, purl: detectorIdentity(rule.purl) } : rule,
  );
  const result = rules.some((rule, index) => rule !== registry.rules[index]) ? { ...registry, rules } : registry;
  detectorRegistries.set(value, result);
  return result;
}

export async function getDataStatus(now?: Date) {
  return dataStatusFrom(await getActiveData(), now, dataOptions.cacheDirectory ?? defaultCacheDirectory());
}

export async function bundledRules(): Promise<RegistryV2Rule[]> {
  const data = await getActiveData();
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

export function usesLegacyRegistry(data: ActiveData): boolean {
  return legacySnapshots.has(data);
}

export async function lookupProduct(name: string, version?: string) {
  const data = await getActiveData();
  const current = await import("@velella/ebb/lookup");
  if (!usesLegacyRegistry(data)) {
    const result = await current.lookupProduct(name, version);
    const purl = detectorIdentity(result.product.purl);
    if (purl === result.product.purl) return result;
    // Keep the product identity stable for CLI output and release schedule selection.
    const productName = purl.slice("pkg:generic/".length);
    return { ...result, product: { ...result.product, purl, id: `generic-${productName}`, name: productName } };
  }
  const legacy = await import("ebb-legacy/lookup");
  try {
    return await legacy.lookupProduct(name, version);
  } catch (error) {
    if (error instanceof legacy.LookupError) throw new current.LookupError(error.message);
    throw error;
  }
}
