import { lineSupported, runtimeSchedule } from "../runtime-lines.js";
import type { RuntimeLine } from "../runtime-lines.js";
import { defineCodemod } from "./kit/define.js";
import { readFile } from "node:fs/promises";
import { isAbsolute, relative, resolve } from "node:path";

import semver from "semver";

import { renderDiff } from "../agent-instructions.js";
import { loadDataFile } from "../ebb-data.js";
import type { Finding, ScanResult } from "../domain.js";
import { validateRegistryV2 } from "@velella/ebb/registry";
import { addDays } from "@velella/ebb/forecast";
import { cooldownDays, cooldownReason, lineReleaseDate } from "../cooldown.js";
import { DEFAULT_MINIMUM_SUPPORT_DAYS } from "../recommend.js";
import { declarationOffset, parsePackageManifest } from "../detectors/npm/manifest.js";
import { MISE_FILE_NAMES, parseMisePins } from "../version-files/mise.js";
import { parseToolVersionEntries } from "../version-files/tool-versions.js";
import { required } from "../required.js";
import type { FilePatch, Refuse } from "./types.js";

/** An exact runtime pin: `20`, `v20`, `20.11`, or `20.11.0`. Ranges such as `>=20`, `^20`, `20.x`, or `18 || 20` never match. */
const EXACT_PIN = /^v?\d+(?:\.\d+){0,2}$/;
const NODE_MAJOR_RANGE = /^vers:semver\/>=(\d+)\.0\.0\|<(\d+)\.0\.0$/;
const NODE_BELOW_MAJOR = /^vers:semver\/<(\d+)\.0\.0$/;
const ENGINES_NODE = /^(\s*"node"\s*:\s*")([^"]*)(")/;

type Runtime = "node" | "python";

interface Pin {
  runtime: Runtime;
  /** Whether the whole line is the pin or the pin is an `engines.node` value inside it. */
  kind: "file" | "engines" | "tool";
  /** The exact value the line pins, or undefined when the line does not hold an exact pin. */
  value(line: string): string | undefined;
  /** Rewrites the pinned value on its line, or returns the line unchanged when it is not an exact pin. */
  rewrite(line: string, target: string): string;
}

/** The files whose whole first line is the pin, and the runtime each one pins. */
const VERSION_FILES: Record<string, Runtime> = {
  ".nvmrc": "node",
  ".node-version": "node",
  ".python-version": "python",
};

function pinFor(finding: Finding): Pin | undefined {
  const path = finding.location.path;
  const name = path.slice(path.lastIndexOf("/") + 1);
  const runtime = VERSION_FILES[name];
  if (runtime)
    return {
      runtime,
      kind: "file",
      value: versionFileValue,
      rewrite: rewriteVersionFile,
    };
  if (name === ".tool-versions" || MISE_FILE_NAMES.has(name))
    return toolPin(name, isRuntimeRule(finding, "node") ? "node" : "python");
  if (name === "package.json")
    return {
      runtime: "node",
      kind: "engines",
      value: enginesValue,
      rewrite: rewriteEngines,
    };
  return undefined;
}

function versionFileValue(line: string): string | undefined {
  const value = line.trim();
  return EXACT_PIN.test(value) ? value : undefined;
}

function enginesValue(line: string): string | undefined {
  const value = ENGINES_NODE.exec(line)?.[2];
  return value && EXACT_PIN.test(value) ? value : undefined;
}

/** Replaces the version in `value` with `target`, keeping a leading `v`; returns undefined when `value` is not an exact pin. */
function pinned(value: string, target: string): string | undefined {
  if (!EXACT_PIN.test(value)) return undefined;
  return `${value.startsWith("v") ? "v" : ""}${target}`;
}

function rewriteVersionFile(line: string, target: string): string {
  const value = line.trim();
  const next = pinned(value, target);
  return next === undefined ? line : line.replace(value, next);
}

function rewriteEngines(line: string, target: string): string {
  const match = ENGINES_NODE.exec(line);
  const next = match && pinned(required(match[2], "engines.node value"), target);
  return match && next !== undefined ? `${match[1]}${next}${match[3]}${line.slice(match[0].length)}` : line;
}

function isRuntimeRule(finding: Finding, runtime: Runtime): boolean {
  return runtime === "node"
    ? finding.ruleId.startsWith("nodejs.runtime.")
    : finding.ruleId.startsWith("python.runtime.");
}

interface Targets {
  lines: Map<number, Pin>;
  findings: Finding[];
}

/**
 * Moves an exact Node.js or Python pin past every runtime rule that covers it. A Node.js pin goes to the lowest line
 * at or above it that no runtime rule covers, so it never stops on a line another rule reports (including a scheduled
 * end of life with an explicit newer replacement); Python goes to the highest end-of-life bound. It handles version files and a literal
 * `engines.node` pin or single lower bound. A finding it
 * cannot rewrite is reported through `refuse` with the reason.
 */
export const runtimePinsFixer = defineCodemod({
  id: "runtime-pins",
  rules: ["nodejs.runtime.*", "python.runtime.*"],
  async plan(result, refuse) {
    const targets = runtimeTargets(result.findings, refuse);
    if (targets.size === 0) return [];
    const resolveTarget = runtimeTarget(result);
    const targetFor = (pin: Pin, value: string) => resolveTarget(pin.runtime, value);
    const patches: FilePatch[] = [];
    for (const [path, entry] of [...targets].sort(([a], [b]) => a.localeCompare(b))) {
      const patch = await planFile(result.root, path, entry, targetFor, resolveTarget.held, refuse);
      if (patch !== undefined) patches.push(patch);
    }
    return patches;
  },
});

/** The pin files that carry a finding of their runtime, each with the pin per line; a finding without a line is refused. */
function runtimeTargets(findings: readonly Finding[], refuse: Refuse | undefined): Map<string, Targets> {
  const targets = new Map<string, Targets>();
  for (const finding of findings) {
    const pin = pinFor(finding);
    if (!pin || !isRuntimeRule(finding, pin.runtime)) continue;
    if (finding.location.line === undefined) {
      refuse?.(finding, "The finding names no line to rewrite.");
      continue;
    }
    const entry: Targets = targets.get(finding.location.path) ?? {
      lines: new Map(),
      findings: [],
    };
    entry.lines.set(finding.location.line, pin);
    entry.findings.push(finding);
    targets.set(finding.location.path, entry);
  }
  return targets;
}

type TargetFor = ((runtime: Runtime, value: string) => Promise<string | undefined>) & {
  /** Why the cooldown held back the line this runtime would have moved to. */
  held: (runtime: Runtime) => string | undefined;
};

/** The target version for a pin: the lowest uncovered Node.js major, or the lowest supported Python line; each registry is read once. */
export function runtimeTarget(result: ScanResult): TargetFor {
  let covered: Promise<Set<number>> | undefined;
  let nodeLines: Promise<RuntimeLine[]> | undefined;
  let python: Promise<string | undefined> | undefined;
  const day = result.asOf ?? result.scannedAt.slice(0, 10);
  const held = new Map<Runtime, string>();
  const nextLine = async (runtime: Runtime, value: string) => {
    if (runtime === "node") {
      return nextSupportedNode(
        await (covered ??= coveredNodeMajors(day)),
        await (nodeLines ??= scheduleLines("node", day)),
        value,
        day,
      );
    }
    const target = await (python ??= lowestSupportedPython(day));
    const current = semver.coerce(value);
    return target && current && semver.lt(current, `${target}.0`) ? target : undefined;
  };
  const select = async (runtime: Runtime, value: string) => {
    const next = await nextLine(runtime, value);
    const days = next === undefined ? 0 : await cooldownDays(result.root);
    if (next === undefined || days === 0) return next;
    const reason = cooldownReason(`${runtime} ${next}`, await lineReleaseDate(runtime, next, day), day, days);
    if (reason === undefined) return next;
    held.set(runtime, reason);
    return undefined;
  };
  return Object.assign(select, { held: (runtime: Runtime) => held.get(runtime) });
}

async function scheduleLines(runtime: "node" | "python", day: string): Promise<RuntimeLine[]> {
  return (await runtimeSchedule(runtime, day)).lines;
}

/** The raised pin file patch, or undefined when nothing can change; declined and unrewritten findings are reported. */
async function planFile(
  root: string,
  path: string,
  { lines, findings }: Targets,
  targetFor: (pin: Pin, value: string) => Promise<string | undefined>,
  held: (runtime: Runtime) => string | undefined,
  refuse: Refuse | undefined,
): Promise<FilePatch | undefined> {
  const absolute = resolve(root, path);
  const inside = relative(resolve(root), absolute);
  if (inside.startsWith("..") || isAbsolute(inside)) {
    for (const finding of findings) refuse?.(finding, "The path resolves outside the repository.");
    return undefined;
  }
  const before = await readFile(absolute, "utf8");
  if (!before.endsWith("\n")) {
    for (const finding of findings) refuse?.(finding, "The pin file does not end with a newline.");
    return undefined;
  }
  const original = before.split("\n");
  validatePins(path, before, lines);
  const text = [...original];
  const rewritten = await rewritePins(text, lines, targetFor);
  const after = text.join("\n");
  // renderDiff treats the text after the last newline as a line; dropping the newline keeps git apply from seeing a phantom one.
  const patch =
    after === before
      ? undefined
      : {
          path,
          diff: renderDiff(path, before.slice(0, -1), after.slice(0, -1)),
        };
  for (const finding of findings) {
    const index = required(finding.location.line, "the finding line") - 1;
    if (rewritten.has(index + 1)) continue;
    const pin = required(lines.get(index + 1), "the pin for the finding line");
    const line = original[index] ?? "";
    const value = pin.value(line);
    const target = value === undefined ? undefined : await targetFor(pin, value);
    const reason = refusalReason(line, pin, target, held(pin.runtime));
    if (reason !== undefined) refuse?.(finding, reason);
  }
  return patch;
}

/** Rewrites each pinned line in `text` in place, and returns the 1-based line numbers that changed. */
async function rewritePins(
  text: string[],
  lines: ReadonlyMap<number, Pin>,
  targetFor: (pin: Pin, value: string) => Promise<string | undefined>,
): Promise<Set<number>> {
  const rewritten = new Set<number>();
  for (let index = 0; index < text.length; index += 1) {
    const pin = lines.get(index + 1);
    const value = pin?.value(required(text[index], "the pinned line"));
    if (!pin || value === undefined) continue;
    const next = await targetFor(pin, value);
    if (next === undefined || (pin.kind === "tool" && !raisesVersion(value, next))) continue;
    const line = pin.rewrite(required(text[index], "the pinned line"), next);
    if (line === text[index]) continue;
    text[index] = line;
    rewritten.add(index + 1);
  }
  return rewritten;
}

/** Why the pin on `line` still holds the finding's value, or undefined when it is already past the target. */
function refusalReason(line: string, pin: Pin, target: string | undefined, held?: string): string | undefined {
  if (pin.value(line) === undefined) {
    if (pin.kind === "tool") return "The tool declaration is not a single literal version.";
    if (pin.kind === "engines" && !ENGINES_NODE.test(line)) return "The file has no `engines.node` value to rewrite.";
    if (pin.kind === "file" && line.trim() === "") return "The file has no version to rewrite.";
    return "The pin is a range, not an exact version.";
  }
  if (target === undefined) {
    if (held !== undefined) return held;
    return pin.runtime === "node"
      ? "The rule names no supported Node.js line."
      : "No supported Python line is known for the scan date.";
  }
  return undefined;
}

/** Every Node.js major an active runtime rule covers; `<18.0.0` covers 0 through 17. */
async function coveredNodeMajors(day: string): Promise<Set<number>> {
  const covered = new Set<number>();
  const horizon = addDays(day, DEFAULT_MINIMUM_SUPPORT_DAYS);
  for (const rule of validateRegistryV2(await loadDataFile("registry/nodejs.json")).rules) {
    if (!rule.id.startsWith("nodejs.runtime.")) continue;
    const range = NODE_MAJOR_RANGE.exec(rule.vers);
    if (range) {
      const major = Number.parseInt(required(range[1], "node major range floor"), 10);
      const replacement = /^Node\.js (\d+)\b/.exec(rule.replacement ?? "")?.[1];
      const scheduledUpgrade = Number(replacement) > major && rule.deadline !== undefined && rule.deadline < horizon;
      if (rule.event !== "scheduled-end-of-life" || scheduledUpgrade) covered.add(major);
      continue;
    }
    const below = NODE_BELOW_MAJOR.exec(rule.vers);
    if (below)
      for (let major = 0; major < Number.parseInt(required(below[1], "node below major"), 10); major += 1)
        covered.add(major);
  }
  return covered;
}

/** The lowest already released Node.js major at or above `value` that no runtime rule covers. */
function nextSupportedNode(
  covered: Set<number>,
  lines: readonly RuntimeLine[],
  value: string,
  day: string,
): string | undefined {
  const major = Number.parseInt(value.replace(/^v/, ""), 10);
  if (!Number.isInteger(major)) return undefined;
  let next = major;
  while (covered.has(next)) next += 1;
  const release = lines.find((line) => line.line === String(next));
  return next > major && release && lineSupported(release, day) ? String(next) : undefined;
}

/** The lowest Python release line Ebb reports as supported on `day`, such as `3.11`. */
async function lowestSupportedPython(day: string): Promise<string | undefined> {
  const lines = (await scheduleLines("python", day)).filter((line) => lineSupported(line, day));
  let lowest: string | undefined;
  for (const line of lines) {
    if (!/^\d+\.\d+$/.test(line.line)) continue;
    if (lowest === undefined || semver.lt(`${line.line}.0`, `${lowest}.0`)) lowest = line.line;
  }
  return lowest;
}

function toolPin(name: string, runtime: Runtime): Pin {
  const tool = runtime === "node" ? "(?:nodejs|node)" : "python";
  const syntax =
    name === ".tool-versions"
      ? new RegExp(`^([ \\t]*${tool}[ \\t]+)(v?\\d+(?:\\.\\d+){0,2})([ \\t]*(?:#.*)?\\r?)$`)
      : new RegExp(`^([ \\t]*["']?${tool}["']?[ \\t]*=[ \\t]*["'])(v?\\d+(?:\\.\\d+){0,2})(["'][ \\t]*(?:#.*)?\\r?)$`);
  return {
    kind: "tool",
    runtime,
    value: (line) => syntax.exec(line)?.[2],
    rewrite: (line, target) =>
      line.replace(
        syntax,
        (_, prefix: string, version: string, tail: string) => `${prefix}${pinned(version, target)}${tail}`,
      ),
  };
}

/** Only edit the same single tool pin the detector parser recognized. */
function validateToolPins(path: string, before: string, lines: Map<number, Pin>): void {
  const asdf = path.endsWith(".tool-versions");
  const pins = asdf
    ? parseToolVersionEntries(before, { spacedComments: true })
    : parseMisePins(before).map(({ line, tool, value }) => ({ line, tool, versions: [value] }));
  for (const [line, pin] of lines) {
    const declarations = pins.filter((entry) => entry.line === line);
    const entry = declarations[0];
    const tools = pin.runtime === "node" ? ["nodejs", "node"] : ["python"];
    if (declarations.length !== 1 || !entry || !tools.includes(entry.tool) || entry.versions.length !== 1) {
      lines.set(line, { ...pin, value: () => undefined });
    }
  }
}

function validatePins(path: string, before: string, lines: Map<number, Pin>): void {
  if (path.endsWith(".tool-versions") || MISE_FILE_NAMES.has(path.slice(path.lastIndexOf("/") + 1))) {
    validateToolPins(path, before, lines);
    return;
  }
  if (!path.endsWith("package.json")) return;
  const version = readEnginesNode(before);
  const offset = declarationOffset(before, "engines", "node");
  if (offset === undefined) return;
  const prefixLines = before.slice(0, offset).split("\n");
  const line = prefixLines.length;
  const column = prefixLines[line - 1]?.length ?? 0;
  const pin = lines.get(line);
  if (pin === undefined || version === undefined) return;
  const floor = /^(>=\s*)(v?\d+(?:\.\d+){0,2})$/.exec(version);
  if (!floor) return;
  lines.set(line, {
    ...pin,
    value: (text) => (ENGINES_NODE.exec(text.slice(column))?.[2] === version ? floor[2] : undefined),
    rewrite: (text, target) =>
      text.slice(0, column) +
      text
        .slice(column)
        .replace(
          ENGINES_NODE,
          (_, key: string, _value: string, end: string) =>
            `${key}${floor[1]}${floor[2]?.startsWith("v") ? "v" : ""}${target}${end}`,
        ),
  });
}

function readEnginesNode(before: string): string | undefined {
  try {
    const value = parsePackageManifest(before).engines?.node;
    return typeof value === "string" ? value : undefined;
  } catch {
    return undefined;
  }
}

function raisesVersion(original: string, target: string): boolean {
  const previous = semver.coerce(original);
  const next = semver.coerce(target);
  return !!previous && !!next && semver.gt(next, previous);
}
