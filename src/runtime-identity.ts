import { createCanonicalAliases } from "@velella/ebb/purl";

// Offing detectors index runtime rules by the generic identities used by older bundles.
const runtimeAliases = createCanonicalAliases();

export function detectorIdentity(purl: string): string {
  return runtimeAliases.get(purl) ?? purl;
}
