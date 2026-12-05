import { withLegacyProvenance } from "../ebb-provenance.js";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";

import type { ActionVersions } from "./parse-workflow.js";
import { isRecord, record } from "./references.js";
import type { BrowserPrediction } from "./predictions.js";

export interface ForecastSignature {
  publicKey: string;
  signature: string;
}

export interface ForecastDataRelease extends ForecastSignature {
  file: string;
  version: string;
}

/** P-256 metadata from Ebb's Sigstore-verified data-v2026.12.04 release. */
export const forecastDataRelease = Object.freeze<ForecastDataRelease>({
  file: "ebb-data-2026.12.04.json",
  version: "2026.12.04",
  publicKey:
    "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE0/tKZYbyb+PrWXrRAO+SMB6bG0E306QMSViKAyJYvh8SeeOIwICwBCXsMVP/pNZODWOJF7ArAFrhKtJZRy8wwA==",
  signature: "KmQu6u2X4/kvXGWt2D9uBe0sjAOMrYSIsB5WC5de/lez86z9fkAhu+B+Aly0S94U3iS0zCFRTyU/59QUlebaRQ==",
});

export interface ForecastData {
  version: string;
  rules: RegistryV2Rule[];
  actionVersions: ActionVersions;
  predictions?: readonly BrowserPrediction[];
}

function base64(value: string): Uint8Array<ArrayBuffer> {
  return Uint8Array.from(atob(value), (character) => character.charCodeAt(0));
}

function parseActionVersions(value: unknown): ActionVersions {
  const { actions } = record(value);
  if (!isRecord(actions)) throw new Error("The Ebb bundle is missing the GitHub Actions version map.");
  return new Map(
    Object.entries(actions).map(([action, versions]) => {
      if (!isRecord(versions)) throw new Error("The Ebb bundle has an invalid GitHub Actions version map.");
      const pairs = Object.entries(versions).map(([sha, version]): [string, string] => {
        if (typeof version !== "string") throw new Error("The Ebb bundle has an invalid GitHub Actions version.");
        return [sha, version];
      });
      return [action, new Map(pairs)];
    }),
  );
}

/** Verify the release bytes with the Ebb signing key authenticated during the site build. */
export async function verifyBundle(
  bytes: ArrayBuffer | Uint8Array<ArrayBuffer>,
  release: ForecastSignature,
): Promise<ForecastData> {
  const key = await crypto.subtle.importKey(
    "spki",
    base64(release.publicKey),
    { name: "ECDSA", namedCurve: "P-256" },
    false,
    ["verify"],
  );
  const verified = await crypto.subtle.verify(
    { name: "ECDSA", hash: "SHA-256" },
    key,
    base64(release.signature),
    bytes,
  );
  if (!verified) throw new Error("The Ebb data signature could not be verified.");

  const contents: unknown = JSON.parse(new TextDecoder().decode(bytes));
  const bundle = record(contents);
  const { version } = record(bundle.manifest);
  if (typeof version !== "string" || !version) throw new Error("The Ebb bundle is missing a data version.");
  const files = record(bundle.files);
  const rules = ["npm", "nodejs", "python", "github-actions", "dotnet"].flatMap((name) => {
    const registry = files[`registry/${name}.json`];
    return validateRegistryV2(version === "2026.11.11" ? withLegacyProvenance(registry) : registry).rules;
  });
  return { version, rules, actionVersions: parseActionVersions(files["registry/github-actions-shas.json"]) };
}

/** Read only the signed release asset declared by the host. */
export async function loadForecastData(
  read: (name: string) => Promise<Uint8Array>,
  release = forecastDataRelease,
  signal?: AbortSignal,
): Promise<ForecastData> {
  signal?.throwIfAborted();
  if (!/^[A-Za-z0-9][A-Za-z0-9._-]*$/u.test(release.file)) throw new Error("Expected a relative Ebb data filename.");
  const bytes = await read(release.file);
  signal?.throwIfAborted();
  const bundle = await verifyBundle(Uint8Array.from(bytes), release);
  signal?.throwIfAborted();
  if (bundle.version !== release.version) throw new Error("The signed Ebb data version does not match the release.");
  return bundle;
}
