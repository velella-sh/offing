import { defineCodemod } from "./kit/define.js";
import { readFile } from "node:fs/promises";
import { basename, isAbsolute, relative, resolve } from "node:path";

import { findNodeAtLocation, parseTree, type ParseError } from "jsonc-parser";
import semver from "semver";
import { parse as parseToml } from "smol-toml";

import { renderDiff } from "../agent-instructions.js";
import { loadDataFile } from "../ebb-data.js";
import { cooldownDays, cooldownReason, lineReleaseDate } from "../cooldown.js";
import type { Finding, ScanResult } from "../domain.js";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { FilePatch, Refuse } from "./types.js";
import { isClassifierFinding, rewritePythonClassifiers } from "./codemods/shared/python-classifiers.js";
import { patchFor, type Edit } from "./codemods/shared/edits.js";
import { scriptBlock } from "../detectors/python/script-block.js";
import { rewritePythonIni } from "./codemods/shared/python-ini.js";

const REQUIRES_PYTHON = /^(\s*requires-python\s*=\s*)(["'])([^"']*)\2(\s*(?:#.*)?\r?)$/;
const BOUND = /^\s*(>=|<=|<)\s*(\d+(?:\.\d+){0,2})\s*$/;
const TABLE = /^\s*\[([^\]]+)\]\s*(?:#.*)?\r?$/;
const NOTEBOOK_KERNEL_POINTER = "/metadata/language_info/version";
const NOTEBOOK_KERNEL_VERSION = /^\d+\.\d+(?:\.\d+)?$/;

/** Raises Python compatibility floors and tox environments and removes obsolete Trove classifiers. */
export const pythonFixer = defineCodemod({
  id: "python",
  rules: ["python.runtime.eol-*"],
  async plan(result, refuse) {
    const targets = pythonTargets(result.findings);
    if (targets.size === 0) return [];
    const supported = await supportedPythonLine(result);
    if (supported === undefined) {
      for (const finding of [...targets.values()].flat())
        refuse?.(finding, "The registry names no supported Python line for the scan date.");
      return [];
    }

    const day = result.asOf ?? result.scannedAt.slice(0, 10);
    const days = await cooldownDays(result.root);
    const released = days === 0 ? undefined : await lineReleaseDate("python", supported, day);
    const held = cooldownReason(`Python ${supported}`, released, day, days);
    if (held !== undefined) {
      for (const finding of [...targets.values()].flat()) refuse?.(finding, held);
      return [];
    }

    const patches: FilePatch[] = [];
    for (const [path, findings] of [...targets].sort(([a], [b]) => a.localeCompare(b))) {
      const patch = await planFile(result.root, path, findings, supported, refuse);
      if (patch !== undefined) patches.push(patch);
    }
    return patches;
  },
});

/** Groups supported Python packaging files by path and keeps the findings for each file. */
function pythonTargets(findings: readonly Finding[]): Map<string, Finding[]> {
  const targets = new Map<string, Finding[]>();
  for (const finding of findings) {
    const name = basename(finding.location.path);
    if (!["pyproject.toml", "setup.cfg", "tox.ini"].includes(name) && !name.endsWith(".py") && !/\.ipynb$/i.test(name))
      continue;
    targets.set(finding.location.path, [...(targets.get(finding.location.path) ?? []), finding]);
  }
  return targets;
}

/** The newest `X.Y` bound of the end-of-life rules already due on the scan date, or undefined when none is. */
async function supportedPythonLine(result: ScanResult): Promise<string | undefined> {
  const day = result.asOf ?? result.scannedAt.slice(0, 10);
  let target: string | undefined;
  for (const rule of validateRegistryV2(await loadDataFile("registry/python.json")).rules) {
    const bound = /^vers:pypi\/<(\d+\.\d+)$/.exec(rule.vers)?.[1];
    if (
      rule.id.startsWith("python.runtime.eol-") &&
      bound &&
      (!rule.deadline || rule.deadline <= day) &&
      (!target || semver.gt(`${bound}.0`, `${target}.0`))
    )
      target = bound;
  }
  return target;
}

/** Proposes the packaging patch for one file and reports the findings it cannot safely rewrite. */
async function planFile(
  root: string,
  path: string,
  findings: readonly Finding[],
  supported: string,
  refuse: Refuse | undefined,
): Promise<FilePatch | undefined> {
  const decline = (reason: string): undefined => {
    for (const finding of findings) refuse?.(finding, reason);
    return undefined;
  };
  const absolute = resolve(root, path);
  const inside = relative(resolve(root), absolute);
  if (inside.startsWith("..") || isAbsolute(inside)) return decline("The path resolves outside the repository.");
  const before = await readFile(absolute, "utf8").catch(() => undefined);
  if (before === undefined) return decline("The file could not be read.");
  if (!before.endsWith("\n")) return decline("The file does not end with a newline.");

  const name = basename(path);
  if (name.endsWith(".py")) return raiseScript(path, before, findings, supported, refuse);
  if (/\.ipynb$/i.test(name)) return raiseNotebook(path, before, findings, supported, refuse);
  if (name === "setup.cfg" || name === "tox.ini") {
    const after = rewritePythonIni(name, path, before, findings, supported, refuse);
    return after === before ? undefined : { path, diff: renderDiff(path, before.slice(0, -1), after.slice(0, -1)) };
  }

  const bounds = findings.filter((finding) => !isClassifierFinding(finding));
  const classifiers = findings.filter(isClassifierFinding);
  const raised = bounds.length === 0 ? before : raisePyproject(before, bounds, supported, refuse);
  const after = rewritePythonClassifiers(raised, classifiers, refuse);
  return after === before ? undefined : { path, diff: renderDiff(path, before.slice(0, -1), after.slice(0, -1)) };
}

function raisePyproject(
  before: string,
  findings: readonly Finding[],
  supported: string,
  refuse: Refuse | undefined,
): string {
  const decline = (reason: string) => {
    for (const finding of findings) refuse?.(finding, reason);
    return before;
  };
  const document = parseToml(before);
  const original = before.split("\n");
  const state = { project: false };
  const text = original.map((line) => raiseLine(line, state, supported)).join("\n");
  const updated = text === before ? document : parseToml(text);
  if (!isTable(document.project) || !isTable(updated.project))
    return decline("The file has no `[project]` table to edit.");
  if (text !== before) {
    Reflect.set(updated.project, "requires-python", Reflect.get(document.project, "requires-python"));
    if (JSON.stringify(updated) !== JSON.stringify(document))
      return decline("The edit would change other `pyproject.toml` keys.");
  }
  refuseUnchangedLines(findings, original, text.split("\n"), supported, refuse);
  return text;
}

/** Raises `metadata.language_info.version` in a notebook without touching its cells or layout. */
function raiseNotebook(
  path: string,
  before: string,
  findings: readonly Finding[],
  supported: string,
  refuse: Refuse | undefined,
): FilePatch | undefined {
  const kernel = findings.filter(({ location }) => location.jsonPointer === NOTEBOOK_KERNEL_POINTER);
  for (const finding of findings.filter(({ location }) => location.jsonPointer !== NOTEBOOK_KERNEL_POINTER))
    refuse?.(finding, "Only the notebook kernel metadata is rewritten; edit notebook cells by hand.");
  if (kernel.length === 0) return undefined;
  const errors: ParseError[] = [];
  const root = parseTree(before, errors, { disallowComments: true });
  const node = root ? findNodeAtLocation(root, ["metadata", "language_info", "version"]) : undefined;
  if (errors.length > 0 || !root || !node) {
    for (const finding of kernel) refuse?.(finding, "The notebook has no readable metadata.language_info.version.");
    return undefined;
  }
  if (node.type !== "string" || typeof node.value !== "string" || !NOTEBOOK_KERNEL_VERSION.test(node.value)) {
    for (const finding of kernel) refuse?.(finding, "The notebook kernel version is not a literal Python version.");
    return undefined;
  }
  const current = semver.coerce(node.value);
  if (!current || !semver.lt(current, `${supported}.0`)) {
    for (const finding of kernel)
      refuse?.(finding, "The notebook kernel version is not below the supported Python line.");
    return undefined;
  }
  const edit: Edit = { start: node.offset, end: node.offset + node.length, replacement: JSON.stringify(supported) };
  return patchFor(path, before, [edit], true);
}

/** Raises `requires-python` in the top-level table of a PEP 723 block. */
function raiseScript(
  path: string,
  before: string,
  findings: readonly Finding[],
  supported: string,
  refuse: Refuse | undefined,
): FilePatch | undefined {
  const block = scriptBlock(before) ?? [];
  const lines = before.split("\n");
  const state = { project: true };
  const original: string[] = [];
  const raised: string[] = [];
  const edits: Edit[] = [];
  for (const { index, prefix, toml } of block) {
    state.project &&= !TABLE.test(toml);
    original[index] = toml;
    raised[index] = raiseLine(toml, state, supported);
    if (raised[index] === toml) continue;
    const start = lines.slice(0, index).join("\n").length + 1 + prefix.length;
    edits.push({ start, end: start + toml.length, replacement: raised[index] });
  }
  refuseUnchangedLines(findings, original, raised, supported, refuse);
  return patchFor(path, before, edits, true);
}

function isTable(value: unknown): value is object {
  return !!value && typeof value === "object" && !Array.isArray(value);
}

/** Refuses each finding whose line the edit left unchanged, with the reason that line could not be raised. */
function refuseUnchangedLines(
  findings: readonly Finding[],
  original: readonly string[],
  after: readonly string[],
  supported: string,
  refuse: Refuse | undefined,
): void {
  for (const finding of findings) {
    const index = (finding.location.line ?? 0) - 1;
    if (index >= 0 && after[index] !== original[index]) continue;
    const reason = refusalReason(index >= 0 ? original[index] : undefined, supported);
    if (reason !== undefined) refuse?.(finding, reason);
  }
}

/** The line with its `requires-python` lower bound raised; `state.project` tracks the enclosing table. */
function raiseLine(line: string, state: { project: boolean }, target: string): string {
  const table = TABLE.exec(line)?.[1];
  if (table !== undefined) state.project = table.trim() === "project";
  if (!state.project) return line;
  const match = REQUIRES_PYTHON.exec(line);
  if (!match) return line;
  const bound = match[3];
  if (bound === undefined) return line;
  return `${match[1]}${match[2]}${raiseLowerBound(bound, target)}${match[2]}${match[4]}`;
}

/** One literal `>=1.2` bound of a `requires-python` constraint. */
interface PythonBound {
  operator: string;
  version: string;
}

/** The clause's operator and version, or undefined when it is not a literal bound. */
function parseBound(clause: string): PythonBound | undefined {
  const match = BOUND.exec(clause);
  const operator = match?.[1];
  const version = match?.[2];
  return operator === undefined || version === undefined ? undefined : { operator, version };
}

/** Every comma-separated clause as a literal bound, or undefined when one is not. */
function parseBounds(value: string): PythonBound[] | undefined {
  const bounds: PythonBound[] = [];
  for (const clause of value.split(",")) {
    const bound = parseBound(clause);
    if (bound === undefined) return undefined;
    bounds.push(bound);
  }
  return bounds;
}

/** Whether the bound rules out the release; only a lower bound can admit it, and only when it does not exclude it. */
function excludesRelease(bound: PythonBound, release: string): boolean {
  if (bound.operator === ">=") return false;
  return !semver.satisfies(release, `${bound.operator}${semver.coerce(bound.version)?.version}`);
}

/** Why the line was left as it is, or undefined when the constraint already allows the supported target. */
function refusalReason(line: string | undefined, target: string): string | undefined {
  if (line === undefined) return "The finding names no line to rewrite.";
  const match = REQUIRES_PYTHON.exec(line);
  const value = match?.[3];
  if (value === undefined) return "The line is not a literal `requires-python` assignment.";
  const bounds = parseBounds(value);
  if (bounds === undefined) return "The `requires-python` constraint is not a set of literal bounds.";
  const release = `${target}.0`;
  if (bounds.some((bound) => excludesRelease(bound, release)))
    return "The `requires-python` constraint excludes the supported Python version.";
  return undefined;
}

/** Keep upper bounds byte-for-byte and decline constraints that would exclude the supported target. */
function raiseLowerBound(value: string, target: string): string {
  const clauses = value.split(",");
  const bounds = parseBounds(value);
  if (bounds === undefined) return value;
  const release = `${target}.0`;
  if (bounds.some((bound) => excludesRelease(bound, release))) return value;
  return clauses
    .map((clause, index) => {
      const bound = bounds[index];
      if (bound === undefined) return clause;
      const current = semver.coerce(bound.version);
      return bound.operator === ">=" && current && semver.lt(current, release)
        ? clause.replace(bound.version, target)
        : clause;
    })
    .join(",");
}
