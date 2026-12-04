import { EbbError } from "@velella/ebb/errors";
import bundledShas from "./ebb-action-shas.json" with { type: "json" };

export const ACTION_SHA_REGISTRY = "registry/github-actions-shas.json";

// Ebb 0.2.1's npm archive omits the map from its tagged release. Use that exact map
// when Ebb cannot find a packaged copy. Verified downloads supply their own map.
export function missingActionShas(error: unknown): unknown {
  if (error instanceof EbbError && error.code === "package-file-not-found") return bundledShas;
  throw error;
}
