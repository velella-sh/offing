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

export { DataPinError };

let dataOptions: DataSourceOptions = {};
const cachedRules = new WeakMap<ActiveData, Promise<RegistryV2Rule[]>>();

export function configureActiveData(options: DataSourceOptions = {}): void {
  dataOptions = options;
  configureCurrent(options);
}

export function getActiveData(): Promise<ActiveData> {
  return Promise.resolve().then(getCurrent);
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

export async function lookupProduct(name: string, version?: string) {
  const current = await import("@velella/ebb/lookup");
  const result = await current.lookupProduct(name, version);
  const purl = detectorIdentity(result.product.purl);
  if (purl === result.product.purl) return result;
  // Keep the product identity stable for CLI output and release schedule selection.
  const productName = purl.slice("pkg:generic/".length);
  return { ...result, product: { ...result.product, purl, id: `generic-${productName}`, name: productName } };
}
