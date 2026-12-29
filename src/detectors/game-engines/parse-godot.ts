import type { Declaration } from "../declaration-detector.js";

const MAXIMUM_INPUT_BYTES = 1024 * 1024;
/** Godot 4 records the editor's `major.minor` as one of the project features. */
const FEATURES = /^config\/features\s*=\s*PackedStringArray\((.*)\)\s*$/;
const ENGINE_VERSION = /"(\d{1,3}\.\d{1,3})"/;

/** Godot 3 projects record only a `config_version`, which names no release line, so they return nothing. */
export function parseGodotProject(contents: string): Declaration[] {
  if (Buffer.byteLength(contents, "utf8") > MAXIMUM_INPUT_BYTES) return [];
  let section = "";
  for (const [index, line] of contents.split(/\r?\n/).entries()) {
    if (line.startsWith("[")) section = line.trim();
    if (section !== "[application]") continue;
    const features = FEATURES.exec(line)?.[1];
    const value = features === undefined ? undefined : ENGINE_VERSION.exec(features)?.[1];
    if (value !== undefined) return [{ value, line: index + 1 }];
  }
  return [];
}
