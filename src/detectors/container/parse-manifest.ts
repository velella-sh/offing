import { isMap, isScalar, isSeq, LineCounter, parseAllDocuments, visit } from "yaml";

import type { ComposeDeclaration } from "./parse-compose.js";
import { MAXIMUM_INPUT_BYTES } from "./parse-compose.js";
import { isInterpolated, parseImageReference } from "./parse-image.js";

const CONTAINER_LISTS = new Set(["containers", "initContainers"]);

/**
 * Pure, bounded parser for `containers[].image` and `initContainers[].image` in Kubernetes manifests. A document counts
 * only with `apiVersion` and `kind`; Helm templates and invalid YAML produce nothing.
 */
export function parseManifestImages(contents: string): ComposeDeclaration[] {
  if (Buffer.byteLength(contents, "utf8") > MAXIMUM_INPUT_BYTES || !contents.includes("apiVersion")) return [];

  try {
    const lines = new LineCounter();
    const declarations: ComposeDeclaration[] = [];
    for (const document of parseAllDocuments(contents, { lineCounter: lines, merge: false })) {
      const root = document.contents;
      if (document.errors.length > 0 || !isMap(root) || !root.has("apiVersion") || !root.has("kind")) continue;
      visit(document, {
        Pair: (_, pair) => {
          if (!isScalar(pair.key) || !CONTAINER_LISTS.has(String(pair.key.value)) || !isSeq(pair.value)) return;
          for (const item of pair.value.items) {
            const image = isMap(item) ? item.get("image", true) : undefined;
            if (!isScalar(image) || typeof image.value !== "string" || !image.range) continue;
            const value = image.value.trim();
            const line = lines.linePos(image.range[0]).line;
            if (isInterpolated(value)) declarations.push({ kind: "dynamic", value, line });
            else if (parseImageReference(value)) declarations.push({ kind: "image", value, line });
          }
        },
      });
    }
    return declarations;
  } catch {
    return [];
  }
}
