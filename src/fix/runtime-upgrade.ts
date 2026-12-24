/**
 * Moves every place a repository states one runtime to the same LTS (or, without LTS, supported) release line. The
 * places are the ones `offing drift` reads, so drift is empty on the result. Reads files only: it returns patches.
 */
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

import { addDays } from "@velella/ebb/forecast";
import { validateRegistryV2 } from "@velella/ebb/registry";

import { renderDiff } from "../agent-instructions.js";
import { compareReleases } from "../drift/index.js";
import { goDriftCollector } from "../drift/go.js";
import { nodejsDriftCollector } from "../drift/nodejs.js";
import { pythonCollector } from "../drift/python.js";
import type { RuntimePin } from "../drift/types.js";
import { loadDataFile } from "../ebb-data.js";
import { cooldownDays, cooldownReason } from "../cooldown.js";
import { DEFAULT_MINIMUM_SUPPORT_DAYS } from "../recommend.js";
import { lineSupported, runtimeSchedule } from "../runtime-lines.js";
import type { FixPlan, FixRefusal } from "./types.js";

const COLLECTORS = { node: nodejsDriftCollector, python: pythonCollector, go: goDriftCollector };

export type UpgradeRuntime = keyof typeof COLLECTORS;

export const UPGRADE_RUNTIMES = Object.keys(COLLECTORS);

export function isUpgradeRuntime(value: string): value is UpgradeRuntime {
  return Object.hasOwn(COLLECTORS, value);
}

export interface RuntimeUpgrade extends FixPlan {
  runtime: UpgradeRuntime;
  /** The release line every pin moves to; absent when no line qualifies, and then nothing changes. */
  target?: string;
  /** Why this line was chosen, for the pull request. */
  note: string;
}

const FIXER = "runtime-upgrade";
const NAMES: Record<UpgradeRuntime, string> = { node: "Node.js", python: "Python", go: "Go" };
/** Floors these sources state are raised with the pins; `requires-python` and the `go` directive are left alone. */
const RAISED_FLOORS = new Set(["package.json engines.node", "package.json devEngines.runtime"]);
const SINGLE_BOUND = /^(>=|>|\^|~>|~|=)?(\s*)(v?)\d+(?:\.(?:\d+|x|\*))*$/i;
const VERSION = /\d+(?:\.(?:\d+|x|\*))*/;
/** A line that holds one list entry and nothing else: `- 18`, `"3.9"`, or a bare version-file line. */
const ENTRY = /^\s*(?:-\s+)?(["']?)([\w./-]+)\1\s*(?:#.*)?\r?$/;

/** The highest `go.runtime.end-of-support` bound on `day`: the lowest Go line that is still supported. */
async function goFloor(day: string): Promise<string | undefined> {
  const bounds = validateRegistryV2(await loadDataFile("registry/go.json")).rules.flatMap((rule) => {
    if (!rule.id.startsWith("go.runtime.end-of-support-") || !rule.deadline || rule.deadline > day) return [];
    const bound = /<(\d+\.\d+)\.0$/.exec(rule.vers)?.[1];
    return bound ? [bound] : [];
  });
  return bounds.sort(compareReleases).at(-1);
}

/** The line to move to, never below `highest`, the newest release the repository already requires. */
export async function upgradeTarget(
  runtime: UpgradeRuntime,
  day: string,
  highest: string | undefined,
  cooldown = 0,
): Promise<string | undefined> {
  if (runtime === "go") {
    // Ebb dates no Go release, so a cooldown leaves no Go line to select.
    if (cooldown > 0) return undefined;
    const floor = await goFloor(day);
    return floor && highest && compareReleases(highest, floor) > 0 ? highest : floor;
  }
  const lines = (await runtimeSchedule(runtime, day)).lines
    .filter((line) => lineSupported(line, day) && (runtime !== "node" || line.lts))
    .filter((line) => highest === undefined || compareReleases(line.line, highest) >= 0)
    .filter((line) => cooldownReason(line.line, line.start, day, cooldown) === undefined)
    .sort((a, b) => compareReleases(a.line, b.line));
  const horizon = addDays(day, DEFAULT_MINIMUM_SUPPORT_DAYS);
  return (lines.find((line) => (line.end ?? "") >= horizon) ?? lines[0])?.line;
}

/** True for one of several versions that are installed or tested side by side, such as a CI matrix entry. */
function isAlternative(pin: RuntimePin, pins: readonly RuntimePin[]): boolean {
  if (pin.source.includes("matrix")) return true;
  return (
    pin.group !== undefined && pins.filter((other) => other.path === pin.path && other.group === pin.group).length > 1
  );
}

/** The new spelling of a pin's value, or undefined when it cannot be rewritten exactly. */
function respell(pin: RuntimePin, target: string, pins: readonly RuntimePin[]): string | undefined {
  if (pin.kind === "floor") {
    const bound = SINGLE_BOUND.exec(pin.raw);
    if (!bound) return undefined;
    const [, operator = "", space = "", prefix = ""] = bound;
    return `${operator === ">" ? ">=" : operator}${space}${prefix}${target}`;
  }
  // `go.mod` and `go.work` name a toolchain release, not a line, and it may not be older than their `go` directive.
  if (pin.source.endsWith(" toolchain")) {
    const directive = pins.find(
      (other) => other.path === pin.path && other.kind === "floor" && other.release === target,
    )?.raw;
    return `go${directive && directive.split(".").length > 2 ? directive : `${target}.0`}`;
  }
  if (/lts[-/][a-z]+/i.test(pin.raw)) return pin.raw.replace(/lts[-/][a-z]+/i, target);
  const colon = pin.raw.lastIndexOf(":");
  const head = pin.raw.slice(0, colon + 1);
  const tag = pin.raw.slice(colon + 1);
  // A Dev Container tag such as `1-20-bookworm` starts with the image's own version.
  if (pin.source === "devcontainer.json image" && /^\d+-\d/.test(tag))
    return `${head}${tag.replace(/-\d+/, `-${target}`)}`;
  return VERSION.test(tag) ? `${head}${tag.replace(VERSION, target)}` : undefined;
}

function replaceValue(line: string, value: string, next: string): string | undefined {
  const escaped = value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const pattern = new RegExp(`(?<![\\w.])${escaped}(?![\\d.])`);
  return pattern.test(line) ? line.replace(pattern, () => next) : undefined;
}

const unquoted = (value: string): string => value.trim().replace(/^(["'])(.*)\1$/, "$2");

/** Drops the duplicates that moving several alternatives to one line leaves in a list. */
function collapse(lines: string[], group: readonly number[], removed: Set<number>): void {
  const seen = new Set<string>();
  for (const index of group) {
    const line = lines[index] ?? "";
    if (/\[[^\]]*\]/.test(line)) {
      lines[index] = line.replace(/\[([^\]]*)\]/, (_, list: string) => {
        const entries = new Map(list.split(",").map((item) => [unquoted(item), item.trim()]));
        return `[${[...entries.values()].filter(Boolean).join(", ")}]`;
      });
      continue;
    }
    const value = ENTRY.exec(line)?.[2];
    if (value === undefined) continue;
    if (seen.has(value)) removed.add(index);
    seen.add(value);
  }
}

/** A diff `git apply` accepts, also for a file without a final newline, where the whole file is one hunk. */
function fileDiff(path: string, before: string, after: string): string {
  if (before.endsWith("\n")) return renderDiff(path, before.slice(0, -1), after.slice(0, -1));
  const old = before.split("\n");
  const next = after.split("\n");
  const marker = "\\ No newline at end of file";
  return [
    `--- a/${path}`,
    `+++ b/${path}`,
    `@@ -1,${old.length} +1,${next.length} @@`,
    ...old.map((line) => `-${line}`),
    marker,
    ...next.map((line) => `+${line}`),
    marker,
  ].join("\n");
}

/** True for a pin that already is on the line, is a floor that is left alone, or is a newer alternative. */
function keeps(pin: RuntimePin, target: string, alternative: boolean): boolean {
  if (pin.release === undefined || pin.release === target) return true;
  if (pin.kind === "floor") return !RAISED_FLOORS.has(pin.source);
  // A newer alternative stays: the list still includes the chosen line.
  return alternative && compareReleases(pin.release, target) > 0;
}

/** The pin's line moved to `target`, or why it cannot be rewritten exactly. */
function movedLine(
  line: string,
  pin: RuntimePin,
  target: string,
  pins: readonly RuntimePin[],
): { line: string } | { reason: string } {
  if (line.includes("@sha256:")) return { reason: "The image is pinned by digest." };
  const next = respell(pin, target, pins);
  const moved = next === undefined ? undefined : replaceValue(line, pin.raw, next);
  return moved === undefined ? { reason: `\`${pin.raw}\` is not a single version.` } : { line: moved };
}

/** Rewrites one file's pins and returns its new contents; a pin it cannot rewrite is reported through `refuse`. */
function rewriteFile(
  contents: string,
  pins: readonly RuntimePin[],
  target: string,
  refuse: (pin: RuntimePin, reason: string) => void,
): string {
  const lines = contents.split("\n");
  const groups = new Map<string, number[]>();
  const changed = new Set<string>();
  for (const pin of pins) {
    const index = pin.line - 1;
    const alternative = isAlternative(pin, pins);
    const group = alternative ? (pin.group ?? pin.source) : undefined;
    if (group !== undefined) groups.set(group, [...new Set([...(groups.get(group) ?? []), index])]);
    if (keeps(pin, target, alternative)) continue;
    const moved = movedLine(lines[index] ?? "", pin, target, pins);
    if ("reason" in moved) {
      refuse(pin, moved.reason);
      continue;
    }
    lines[index] = moved.line;
    if (group !== undefined) changed.add(group);
  }
  const removed = new Set<number>();
  for (const group of changed) collapse(lines, groups.get(group) ?? [], removed);
  return lines.filter((_, index) => !removed.has(index)).join("\n");
}

/** Why the cooldown allows `target`, and which newer lines it held back. */
async function cooldownStory(
  runtime: UpgradeRuntime,
  day: string,
  highest: string | undefined,
  target: string | undefined,
  cooldown: number,
): Promise<string> {
  if (runtime === "go") return `Ebb records no release date for Go releases (cooldown: ${cooldown} days).`;
  const { lines } = await runtimeSchedule(runtime, day);
  const chosen = lines.find((line) => line.line === target);
  const held = lines
    .filter((line) => lineSupported(line, day) && (runtime !== "node" || line.lts))
    .filter((line) => compareReleases(line.line, target ?? highest ?? "0") > 0 || (!target && line.line === highest))
    .flatMap((line) => cooldownReason(`${NAMES[runtime]} ${line.line}`, line.start, day, cooldown) ?? []);
  const passed = chosen
    ? [`${NAMES[runtime]} ${chosen.line} was released on ${chosen.start}, so it passes the ${cooldown}-day cooldown.`]
    : [];
  return [...passed, ...held].join(" ");
}

/** Plans the one change set that moves `runtime` to one line everywhere the repository states it. */
export async function planRuntimeUpgrade(root: string, runtime: UpgradeRuntime, day: string): Promise<RuntimeUpgrade> {
  const pins = await COLLECTORS[runtime].collect(root);
  const highest = pins
    .filter((pin) => !isAlternative(pin, pins))
    .flatMap((pin) => (pin.release === undefined ? [] : [pin.release]))
    .sort(compareReleases)
    .at(-1);
  const cooldown = await cooldownDays(root);
  const target = await upgradeTarget(runtime, day, highest, cooldown);
  const name = NAMES[runtime];
  const why = cooldown === 0 ? "" : ` ${await cooldownStory(runtime, day, highest, target, cooldown)}`;
  if (target === undefined) {
    const floor = highest === undefined ? "" : ` at or above ${highest}`;
    const none = `No supported ${name} line${floor} ${cooldown === 0 ? "is known" : "can be selected"} on ${day}.`;
    return { runtime, note: none + why, patches: [], refusals: [] };
  }
  const note =
    runtime === "node"
      ? `Runtime upgrade: every Node.js version moves to ${target}, a supported LTS line.`
      : `Runtime upgrade: ${name} has no LTS line, so every ${name} version moves to the next supported line, ${target}.`;

  const refusals: FixRefusal[] = [];
  const refuse = (pin: RuntimePin, reason: string): void => {
    refusals.push({
      fixer: FIXER,
      findingId: `${FIXER}:${pin.path}:${pin.line}`,
      ruleId: `${FIXER}.${runtime}`,
      path: pin.path,
      line: pin.line,
      reason,
    });
  };
  const moved = await moveRuntimePins(root, pins, target, refuse);
  const patches = moved.map(({ path, before, after }) => ({ fixer: FIXER, path, diff: fileDiff(path, before, after) }));
  return { runtime, target, note: note + why, patches, refusals };
}

/** Moves the pins one collector read to `target`, and returns each changed file. Writes nothing. */
export async function moveRuntimePins(
  root: string,
  pins: readonly RuntimePin[],
  target: string,
  refuse: (pin: RuntimePin, reason: string) => void,
): Promise<{ path: string; before: string; after: string }[]> {
  for (const pin of pins) {
    // A `go-version-file` input and an `ARG`-fed `FROM` defer to a value this plan already covers.
    if (pin.release !== undefined || pin.source.endsWith("go-version-file")) continue;
    if (pin.raw.includes("$") && pins.some((other) => other.path === pin.path && other.source.endsWith(" ARG")))
      continue;
    refuse(pin, pin.unresolved ?? "The version cannot be read offline.");
  }

  const changes = [];
  for (const path of [...new Set(pins.map((pin) => pin.path))].sort()) {
    const before = await readFile(resolve(root, path), "utf8");
    const own = pins.filter((pin) => pin.path === path);
    const after = rewriteFile(before, own, target, refuse);
    if (after !== before) changes.push({ path, before, after });
  }
  return changes;
}
