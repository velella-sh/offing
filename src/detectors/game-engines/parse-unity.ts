import type { Declaration } from "../declaration-detector.js";

const MAXIMUM_INPUT_BYTES = 1024 * 1024;
/** `2021.3.45f1`: the release suffix is not part of the version a rule names. */
const EDITOR_VERSION = /^m_EditorVersion:\s*(\d{1,5}\.\d{1,3}\.\d{1,4})(?:[abfp]\d+(?:c\d+)?)?\s*$/;

export function parseUnityVersion(contents: string): Declaration[] {
  if (Buffer.byteLength(contents, "utf8") > MAXIMUM_INPUT_BYTES) return [];
  for (const [index, line] of contents.split(/\r?\n/).entries()) {
    const value = EDITOR_VERSION.exec(line)?.[1];
    if (value !== undefined) return [{ value, line: index + 1 }];
  }
  return [];
}
