import type { Finding } from "./domain.js";
import { cachePaidSupport, withoutPaidSupport } from "./paid-support.js";

const versions = new WeakMap<object, string>();

type CachedVersion = { offingForecastVersion?: string };

/** Record only the release named by the declaration. */
export function withForecastVersion<T extends object>(finding: T, version: string | undefined): T {
  if (version !== undefined) versions.set(finding, version);
  return finding;
}

/** Keep private detector evidence on the engine's attributed finding for cache serialization. */
export function cacheFindingVersion(finding: Finding, detection: object): Finding & CachedVersion {
  const version = versions.get(detection);
  const carried = cachePaidSupport(finding, detection);
  return version === undefined ? carried : { ...carried, offingForecastVersion: version };
}

/** Move cache metadata out of the public finding, so scan JSON and the SDK keep their existing shape. */
export function publicFinding(finding: Finding): Finding {
  const { offingForecastVersion, ...rest }: Finding & CachedVersion = finding;
  if (offingForecastVersion === undefined) return withoutPaidSupport(finding);
  const result = withoutPaidSupport(rest);
  if (typeof offingForecastVersion === "string") versions.set(result, offingForecastVersion);
  return result;
}

export function forecastVersion(finding: object): string | undefined {
  return versions.get(finding);
}
