import { member, readJsonLines, type JsonNode } from "../json-lines.js";

/**
 * Parser for a WebExtension `manifest.json`.
 *
 * File contents are untrusted input, so this parser is pure and bounded (`readJsonLines` limits size and depth).
 * Chrome allows comments in a manifest, so they are skipped. It returns `undefined` for:
 *
 *   - anything that is not a JSON object with a literal `manifest_version` of 2 or 3, such as a web app manifest.
 */

export interface ManifestKey {
  key: "browser_action" | "page_action" | "browser_style";
  line: number;
}

export interface ExtensionManifest {
  version: "2" | "3";
  /** The 1-based line of `manifest_version`. */
  line: number;
  keys: ManifestKey[];
  /** The manifest declares Firefox (Gecko) settings. */
  gecko: boolean;
}

/** The manifest keys that may declare `browser_style`. */
const STYLED_KEYS = ["action", "browser_action", "page_action", "sidebar_action", "options_ui"];

export function parseBrowserExtensions(contents: string): ExtensionManifest | undefined {
  const root: JsonNode | undefined = readJsonLines(contents, { comments: true });
  const declared = member(root, "manifest_version");
  const value = declared?.value;
  if (value?.kind !== "other" || (value.raw !== "2" && value.raw !== "3")) return undefined;

  const keys: ManifestKey[] = [];
  for (const key of ["browser_action", "page_action"] as const) {
    const found = member(root, key);
    if (found) keys.push({ key, line: found.keyLine });
  }
  for (const parent of STYLED_KEYS) {
    const style = member(member(root, parent)?.value, "browser_style");
    // `false` switches the deprecated styles off.
    if (style?.value.kind === "boolean" && style.value.value) keys.push({ key: "browser_style", line: style.keyLine });
  }

  const gecko = ["browser_specific_settings", "applications"].some(
    (key) => member(member(root, key)?.value, "gecko") !== undefined,
  );
  return { version: value.raw, line: value.line, keys, gecko };
}
