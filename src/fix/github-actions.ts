import { defineCodemod } from "./kit/define.js";
import { readFile } from "node:fs/promises";
import { isAbsolute, relative, resolve } from "node:path";

import { patchFor } from "./codemods/shared/edits.js";
import type { Edit } from "./codemods/shared/edits.js";
import { planRunnerLabels } from "./codemods/shared/runner-labels.js";
import { isSetupRuntimeFinding, setupRuntimePlanner } from "./codemods/shared/setup-runtime.js";
import { undatedReason } from "../cooldown.js";
import { loadShaRegistry } from "../detectors/github-actions.js";
import { resolveReference, SHA_PATTERN, withCommentVersion } from "../detectors/github-actions-reference.js";
import type { Finding, ScanResult } from "../domain.js";
import type { FilePatch, Refuse } from "./types.js";

/** `actions/checkout@v5 or later`: the only replacement wording that names an exact action and major version. */
const ACTION_REPLACEMENT = /^([a-z0-9._-]+\/[a-z0-9._/-]+)@v(\d+) or later$/i;
/** `owner/new@v3` or `owner/new@<sha> # v3.1.1`: a successor whose inputs `fix --check-inputs` has compared. */
export const ACTION_SWAP = /^([a-z0-9._-]+\/[a-z0-9._-]+)@(v\d+|[0-9a-f]{40} # v\d+\.\d+\.\d+)$/i;
const USES_LINE = /^(\s*(?:-\s*)?uses\s*:\s*["']?)([^\s#"']+)(.*)$/;
const TAG_REF = /^v?(\d+)(?:\.\d+){0,2}$/;
const EXACT_TAG = /^v?(\d+)\.\d+\.\d+$/;
/** What may follow a pinned reference: a closing quote and a comment. */
const PIN_SUFFIX = /^(["']?)(?:(\s+)(#.*?))?(\s*)$/;

const UNRECORDED_PIN = "The pinned SHA is not a recorded release, so its version cannot be checked.";

/** The commit SHAs of one action, each with the release tag it was recorded for. */
type Pins = ReadonlyMap<string, string> | undefined;

interface Rewrite {
  line: string;
  /** Where a reviewer can check a new SHA. */
  source?: string;
}

interface ActionEdit {
  action: string;
  major: number;
}

interface Targets {
  lines: Map<number, ActionEdit>;
  /** The successor reference to write, by line. */
  swaps: Map<number, string>;
  findings: Finding[];
  runtimes: Finding[];
  runners: Finding[];
}

/** Records the rewrite one action finding asks for, or refuses it. */
function addActionTarget(
  entry: Targets,
  finding: Finding,
  refuse: Refuse | undefined,
  held: string | undefined,
): boolean {
  const { line } = finding.location;
  if (line === undefined || held !== undefined) {
    refuse?.(finding, line === undefined ? "The finding names no line to rewrite." : (held ?? ""));
    return false;
  }
  const edit = actionEdit(finding);
  if (ACTION_SWAP.test(finding.replacement ?? "")) entry.swaps.set(line, finding.replacement ?? "");
  else if (edit) entry.lines.set(line, edit);
  else {
    refuse?.(finding, unwritable(finding));
    return false;
  }
  entry.findings.push(finding);
  return true;
}

function collectTargets(
  result: ScanResult,
  refuse: Refuse | undefined,
  held: string | undefined,
  runnersHeld: string | undefined,
): Map<string, Targets> {
  const targets = new Map<string, Targets>();
  for (const finding of result.findings) {
    const path = finding.location.path;
    if (!path.startsWith(".github/workflows/")) continue;
    const entry: Targets = targets.get(path) ?? {
      lines: new Map(),
      swaps: new Map(),
      findings: [],
      runtimes: [],
      runners: [],
    };
    if (isSetupRuntimeFinding(finding)) {
      entry.runtimes.push(finding);
      targets.set(path, entry);
      continue;
    }
    if (finding.ruleId.startsWith("github-actions.runner.")) {
      if (runnersHeld !== undefined) {
        refuse?.(finding, runnersHeld);
        continue;
      }
      entry.runners.push(finding);
      targets.set(path, entry);
      continue;
    }
    if (!isActionRule(finding.ruleId)) continue;
    if (addActionTarget(entry, finding, refuse, held)) targets.set(path, entry);
  }
  return targets;
}

function unwritable({ ruleId, replacement }: Finding): string {
  if (ruleId.startsWith("github-actions.archived.") && replacement)
    return `Ebb names ${replacement} as the successor. Run \`offing fix --check-inputs\` to replace it when the inputs are equivalent.`;
  const suggestion = replacement ? ` Suggested replacement: ${replacement}.` : "";
  return `The rule's replacement does not name an action and a major version.${suggestion}`;
}

/** Writes the successor over the action, its ref and, for a pin, the old version comment. */
function swapLine(line: string, swap: string): Rewrite | string {
  const [, prefix = "", target, suffix = ""] = USES_LINE.exec(line) ?? [];
  if (target === undefined) return "The line is not a `uses:` reference.";
  const [reference = "", tag] = swap.split(" # ");
  if (!tag) return { line: `${prefix}${reference}${suffix}` };
  const match = PIN_SUFFIX.exec(suffix);
  if (!match) return "The text after the reference is not a comment.";
  const [, quote = "", gap = " ", , end = ""] = match;
  const repository = reference.slice(0, reference.indexOf("@"));
  return {
    line: `${prefix}${reference}${quote}${gap}# ${tag}${end}`,
    source: `Check the SHA of ${reference} at https://github.com/${repository}/releases/tag/${tag}`,
  };
}

function rewriteActions(
  original: string[],
  { lines, swaps, findings }: Pick<Targets, "lines" | "swaps" | "findings">,
  shas: ReadonlyMap<string, Pins>,
  refuse: Refuse | undefined,
): { updated: string[]; sources: Set<string> } {
  const updated = [...original];
  const sources = new Set<string>();
  for (const finding of findings) {
    const index = (finding.location.line ?? 0) - 1;
    const edit = lines.get(index + 1);
    const swap = swaps.get(index + 1);
    const rewrite = swap
      ? swapLine(original[index] ?? "", swap)
      : edit && rewriteLine(original[index], edit, shas.get(edit.action));
    if (typeof rewrite === "string") refuse?.(finding, rewrite);
    if (typeof rewrite !== "object") continue;
    updated[index] = rewrite.line;
    if (rewrite.source) sources.add(rewrite.source);
  }
  return { updated, sources };
}

/**
 * Rewrites `uses: owner/action@vN` to the major version the rule names, and runner labels to the label the rule names.
 * A SHA pin moves to the newest release of that major in the bundled SHA map, together with its version comment.
 * Floating references are left alone.
 */
export const githubActionsUsesFixer = defineCodemod({
  id: "github-actions-uses",
  rules: ["github-actions.*", "nodejs.runtime.*", "python.runtime.*"],
  async plan(result, refuse) {
    const targets = collectTargets(
      result,
      refuse,
      await undatedReason(result.root, "A newer action release"),
      await undatedReason(result.root, "A newer runner image"),
    );
    const planRuntime = setupRuntimePlanner(result);
    const shas = await loadShaRegistry();

    const patches: FilePatch[] = [];
    for (const [path, { lines, swaps, findings, runtimes, runners }] of [...targets].sort(([a], [b]) =>
      a.localeCompare(b),
    )) {
      const decline = (reason: string) => {
        for (const finding of [...findings, ...runtimes, ...runners]) refuse?.(finding, reason);
      };
      const absolute = resolve(result.root, path);
      const inside = relative(resolve(result.root), absolute);
      if (inside.startsWith("..") || isAbsolute(inside)) {
        decline("The path resolves outside the repository.");
        continue;
      }
      const before = await readFile(absolute, "utf8").catch(() => undefined);
      if (before === undefined) {
        decline("The workflow file could not be read.");
        continue;
      }
      if (!before.endsWith("\n")) {
        decline("The workflow file does not end with a newline.");
        continue;
      }
      const runtimeEdits = await planRuntime(before, runtimes, refuse);
      const runnerEdits = await planRunnerLabels(before, runners, refuse);
      const original = before.split("\n");
      const { updated, sources } = rewriteActions(original, { lines, swaps, findings }, shas, refuse);
      const patch = patchFor(path, before, [...runtimeEdits, ...runnerEdits, ...actionEdits(original, updated)], true);
      if (patch) patches.push(sources.size > 0 ? Object.assign(patch, { warnings: [...sources] }) : patch);
    }
    return patches;
  },
});

function actionEdits(original: string[], updated: string[]): Edit[] {
  let offset = 0;
  return original.flatMap((line, index) => {
    const start = offset;
    offset += line.length + 1;
    const replacement = updated[index];
    return replacement !== undefined && replacement !== line ? [{ start, end: start + line.length, replacement }] : [];
  });
}

function actionEdit(finding: Finding): ActionEdit | undefined {
  if (finding.location.line === undefined || !finding.location.path.startsWith(".github/workflows/")) return undefined;
  const match = ACTION_REPLACEMENT.exec(finding.replacement ?? "");
  const action = match?.[1];
  const major = match?.[2];
  return action === undefined || major === undefined
    ? undefined
    : { action: action.toLowerCase(), major: Number(major) };
}

/** The action and both refs a finding's edit would move `line` between, or undefined when it leaves the line. */
export function actionBump(
  finding: Finding,
  line: string,
  shas: ReadonlyMap<string, Pins>,
): { action: string; from: string; to: string } | undefined {
  const edit = isSetupRuntimeFinding(finding) || !isActionRule(finding.ruleId) ? undefined : actionEdit(finding);
  const rewrite = edit && rewriteLine(line, edit, shas.get(edit.action));
  if (typeof rewrite !== "object") return undefined;
  const before = USES_LINE.exec(line)?.[2] ?? "";
  const after = USES_LINE.exec(rewrite.line)?.[2] ?? "";
  const separator = before.lastIndexOf("@");
  return {
    action: before.slice(0, separator),
    from: before.slice(separator + 1),
    to: after.slice(separator + 1),
  };
}

/** The rewritten line, the reason it stays unchanged, or undefined when there is nothing left to raise. */
function rewriteLine(line: string | undefined, edit: ActionEdit, pins: Pins): Rewrite | string | undefined {
  if (line === undefined) return "The finding names no line to rewrite.";
  const match = USES_LINE.exec(line);
  const [, prefix = "", target, suffix = ""] = match ?? [];
  if (target === undefined) return "The line is not a `uses:` reference.";
  const separator = target.lastIndexOf("@");
  if (separator <= 0 || target.slice(0, separator).toLowerCase() !== edit.action)
    return "The line names a different action than the rule.";
  const name = target.slice(0, separator);
  const reference = target.slice(separator + 1);
  if (SHA_PATTERN.test(reference)) return rewritePin({ prefix: `${prefix}${name}@`, reference, suffix }, edit, pins);
  const current = TAG_REF.exec(reference);
  if (!current) return "The reference is not a version tag; a branch or floating reference is left alone.";
  if (Number(current[1]) >= edit.major) return undefined;
  return { line: `${prefix}${name}@v${edit.major}${suffix}` };
}

/** Moves a SHA pin and its version comment to the target release; refuses rather than guess a SHA. */
function rewritePin(
  { prefix, reference, suffix }: { prefix: string; reference: string; suffix: string },
  edit: ActionEdit,
  pins: Pins,
): Rewrite | string | undefined {
  const match = PIN_SUFFIX.exec(suffix);
  if (!match) return "The text after the pinned SHA is not a version comment.";
  const [, quote = "", gap = " ", comment, end = ""] = match;
  const recorded = pins?.get(reference.toLowerCase());
  if (recorded === undefined) return UNRECORDED_PIN;
  const current = resolveReference(reference, comment, pins);
  if (!current) return "The version comment of the pinned SHA cannot be read.";
  const major = majorOf(recorded);
  if (majorOf(current.version) !== major)
    return `The version comment says ${current.version}, but the pinned SHA is recorded as ${recorded}.`;
  if (major >= edit.major) return undefined;
  const newest = newestPin(pins, edit.major);
  if (!newest) return `No commit SHA is recorded for ${edit.action}@v${edit.major}.`;
  const [sha, tag] = newest;
  const updated = comment ? withCommentVersion(comment, tag) : `# ${tag}`;
  const repository = edit.action.split("/", 2).join("/");
  return {
    line: `${prefix}${sha}${quote}${gap}${updated}${end}`,
    source: `${edit.action} is pinned to ${sha} (${tag}). Check the SHA at https://github.com/${repository}/releases/tag/${tag}`,
  };
}

function majorOf(version: string): number {
  return Number(version.replace(/^v/, "").split(".")[0]);
}

/** The highest exact release of one major that has a recorded SHA. */
export function newestPin(pins: Pins, major?: number): [string, string] | undefined {
  return [...(pins ?? [])]
    .filter(([, tag]) => EXACT_TAG.test(tag) && (major === undefined || majorOf(tag) === major))
    .sort(([, a], [, b]) => b.localeCompare(a, "en", { numeric: true }))[0];
}

function isActionRule(id: string): boolean {
  return id.startsWith("github-actions.") && !id.startsWith("github-actions.workflow-command.");
}
