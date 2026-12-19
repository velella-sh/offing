import { decodeRegistry } from "@velella/ebb/packed/compact-registry";

/** Ebb packs npm registries, while editable registries and fixtures use plain JSON. */
export function parseRegistry(text: string): unknown {
  return decodeRegistry(JSON.parse(text));
}
