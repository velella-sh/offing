import type { Finding } from "./domain.js";

const versions = new WeakMap<object, string>();

type CachedVersion = { offingForecastVersion?: string };

/** Record only the release named by the declaration. */
export function withForecastVersion<T extends object>(finding: T, version: string | undefined): T {
  if (version !== undefined) versions.set(finding, version);
  return finding;
}

/** Keep private version evidence on the engine's attributed finding for cache serialization. */
export function cacheFindingVersion(finding: Finding, detection: object): Finding & CachedVersion {
  const version = versions.get(detection);
  return version === undefined ? finding : { ...finding, offingForecastVersion: version };
}

/** Move cache metadata out of the public finding, so scan JSON and the SDK keep their existing shape. */
export function publicFinding(finding: Finding): Finding {
  const cached: Finding & CachedVersion = finding;
  if (cached.offingForecastVersion === undefined) return finding;
  const { offingForecastVersion, ...result } = cached;
  if (typeof offingForecastVersion === "string") versions.set(result, offingForecastVersion);
  return result;
}

export function forecastVersion(finding: object): string | undefined {
  return versions.get(finding);
}
