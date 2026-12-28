import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

import { isScalar, LineCounter, parse, parseDocument, visit } from "yaml";

import { record } from "../agent-drivers/result.js";
import { undatedReason } from "../cooldown.js";
import { loadShaRegistry } from "../detectors/github-actions.js";
import { SHA_PATTERN } from "../detectors/github-actions-reference.js";
import type { Finding, ScanResult } from "../domain.js";
import { actionBump } from "./github-actions.js";
import { planFixReport } from "./index.js";
import { fixers } from "./registry.generated.js";
import type { FixPlan, Fixer } from "./types.js";

/** Where `action.yml` is read from. A token is optional for public actions. */
export interface ActionSource {
  apiUrl?: string | undefined;
  token?: string | undefined;
}

interface ActionMetadata {
  sha: string;
  /** Input definitions by lowercase name; GitHub matches input names without case. */
  inputs: Map<string, Record<string, unknown>>;
}

interface Bump {
  path: string;
  line: number;
  action: string;
  from: string;
  to: string;
}

const COMPARED_FIELDS = ["default", "required", "deprecationMessage"] as const;
const FIXER = "github-actions-uses";

export async function apiGet(source: ActionSource, path: string): Promise<Record<string, unknown> | undefined> {
  const response = await fetch(`${source.apiUrl ?? "https://api.github.com"}${path}`, {
    headers: {
      accept: "application/vnd.github+json",
      "user-agent": "offing",
      "x-github-api-version": "2022-11-28",
      ...(source.token ? { authorization: `Bearer ${source.token}` } : {}),
    },
    signal: AbortSignal.timeout(15_000),
  });
  if (response.status === 404) return undefined;
  if (!response.ok) throw new Error(`GitHub API GET ${path} failed with ${response.status}`);
  return record(await response.json());
}

/** Resolves the ref to a commit first, so the file read is the one that commit holds. */
async function actionMetadata(source: ActionSource, action: string, ref: string): Promise<ActionMetadata> {
  const [owner, repo, ...folder] = action.split("/");
  const sha = (await apiGet(source, `/repos/${owner}/${repo}/commits/${ref}`))?.["sha"];
  if (typeof sha !== "string") throw new Error(`${action}@${ref} names no commit`);
  for (const name of ["action.yml", "action.yaml"]) {
    const file = await apiGet(source, `/repos/${owner}/${repo}/contents/${[...folder, name].join("/")}?ref=${sha}`);
    const content = file?.["content"];
    if (typeof content !== "string") continue;
    const metadata = record(parse(Buffer.from(content, "base64").toString("utf8")));
    if (!metadata) throw new Error(`${action}@${ref} has an unreadable ${name}`);
    const inputs = Object.entries(record(metadata["inputs"]) ?? {}).map(
      ([input, definition]) => [input.toLowerCase(), record(definition) ?? {}] as const,
    );
    return { sha, inputs: new Map(inputs) };
  }
  throw new Error(`${action}@${ref} has no action.yml`);
}

/** The `with` keys of every step, by the line of its `uses`. */
function usedInputs(contents: string): Map<number, string[]> {
  const lines = new LineCounter();
  const document = parseDocument(contents, { lineCounter: lines });
  const used = new Map<number, string[]>();
  visit(document, {
    Map(_, node) {
      const uses = node.get("uses", true);
      if (!isScalar(uses) || !uses.range) return;
      const inputs = record(node.get("with", true)?.toJS(document));
      if (inputs) used.set(lines.linePos(uses.range[0]).line, Object.keys(inputs));
    },
  });
  return used;
}

/** An absent `required` means false, and an absent default or deprecation message means empty. */
function text(definition: Record<string, unknown>, field: string): string {
  const value = definition[field] ?? (field === "required" ? false : "");
  return typeof value === "string" ? value : JSON.stringify(value);
}

function compare(used: readonly string[], before: ActionMetadata, after: ActionMetadata) {
  const removed: string[] = [];
  const changed: string[] = [];
  for (const name of used) {
    const old = before.inputs.get(name.toLowerCase());
    if (!old) continue;
    const next = after.inputs.get(name.toLowerCase());
    if (!next) {
      removed.push(`"${name}"`);
      continue;
    }
    const fields = COMPARED_FIELDS.filter((field) => text(old, field) !== text(next, field));
    if (fields.length) changed.push(`"${name}" (${fields.join(", ")})`);
  }
  return { removed, changed };
}

/** A commit SHA as people quote it; a tag as it is written. */
const shown = (ref: string): string => (SHA_PATTERN.test(ref) ? ref.slice(0, 7) : ref);

/** The major version bumps the fixer would make, one per line, with the inputs that line's step passes. */
async function plannedBumps(result: ScanResult) {
  const files = new Map<string, { lines: string[]; used: Map<number, string[]> } | undefined>();
  const bumps = new Map<string, Bump & { used: string[]; findings: Finding[] }>();
  const shas = await loadShaRegistry();
  for (const finding of result.findings) {
    const { path, line } = finding.location;
    if (line === undefined || !path.startsWith(".github/workflows/")) continue;
    if (!files.has(path)) {
      const contents = await readFile(resolve(result.root, path), "utf8").catch(() => undefined);
      files.set(path, contents === undefined ? undefined : { lines: contents.split("\n"), used: usedInputs(contents) });
    }
    const file = files.get(path);
    const bump = file && actionBump(finding, file.lines[line - 1] ?? "", shas);
    const used = file?.used.get(line);
    if (!bump || !used?.length) continue;
    const key = `${path}:${line}`;
    const findings = [...(bumps.get(key)?.findings ?? []), finding];
    bumps.set(key, { path, line, ...bump, used, findings });
  }
  return [...bumps.values()];
}

interface Comparison {
  held: Map<Finding, string>;
  warnings: { path: string; text: string }[];
}

async function compareBumps(result: ScanResult, source: ActionSource): Promise<Comparison> {
  const comparison: Comparison = { held: new Map(), warnings: [] };
  // The fixer refuses every action bump of an undated repository itself.
  if (await undatedReason(result.root, "A newer action release")) return comparison;
  const cache = new Map<string, Promise<ActionMetadata>>();
  const read = (action: string, ref: string) => {
    const key = `${action}@${ref}`;
    const known = cache.get(key) ?? actionMetadata(source, action, ref);
    cache.set(key, known);
    return known;
  };
  for (const { path, line, action, from, to, used, findings } of await plannedBumps(result)) {
    const say = (message: string) => comparison.warnings.push({ path, text: `${path}:${line}: ${message}` });
    try {
      const [before, after] = await Promise.all([read(action, from), read(action, to)]);
      const { removed, changed } = compare(used, before, after);
      const compared = `compared action.yml at ${before.sha.slice(0, 7)} and ${after.sha.slice(0, 7)}`;
      if (removed.length) {
        const reason = `${action}@${shown(to)} removes input ${removed.join(", ")} that this step uses (${compared}), so it stays on ${shown(from)}.`;
        for (const finding of findings) comparison.held.set(finding, reason);
        say(reason);
      }
      if (changed.length)
        say(`${action}@${shown(to)} changes input ${changed.join(", ")} that this step uses (${compared}).`);
    } catch (error) {
      const cause = error instanceof Error ? error.message : String(error);
      say(
        `the inputs of ${action}@${shown(from)} and @${shown(to)} were not compared (${cause}). Check them before merging.`,
      );
    }
  }
  return comparison;
}

function addHeld(plan: FixPlan, held: Comparison["held"]): void {
  for (const [finding, reason] of held) {
    const { path, line } = finding.location;
    plan.refusals.push({
      fixer: FIXER,
      findingId: finding.id,
      ruleId: finding.ruleId,
      path,
      ...(line === undefined ? {} : { line }),
      reason,
    });
  }
  plan.refusals.sort((a, b) => a.path.localeCompare(b.path) || (a.line ?? 0) - (b.line ?? 0));
}

/** A held step has no patch of its own, so its warning travels with any other change to the file. */
function addWarnings(plan: FixPlan, warnings: Comparison["warnings"]): void {
  for (const patch of plan.patches) {
    const texts = warnings.filter(({ path }) => path === patch.path).map((warning) => warning.text);
    if (texts.length) patch.warnings = [...(patch.warnings ?? []), ...texts];
  }
}

/**
 * Plans the fixes after comparing the `action.yml` of both versions of every action the plan would raise. A step that
 * passes an input the new version no longer declares keeps its version; a changed input is a warning. `plannedFrom` is
 * the scan without the held findings, so the same plan can be rebuilt offline. `held` is one log line per held step.
 */
export async function planCheckedFixes(
  result: ScanResult,
  source: ActionSource,
  available: Fixer[] = fixers,
): Promise<{ plan: FixPlan; plannedFrom: ScanResult; held: string[] }> {
  const { held, warnings } = await compareBumps(result, source);
  const plannedFrom = { ...result, findings: result.findings.filter((finding) => !held.has(finding)) };
  const plan = await planFixReport(plannedFrom, available);
  addHeld(plan, held);
  addWarnings(plan, warnings);
  // An input name comes from the workflow, so a line break must not reach the log as a workflow command.
  const lines = [...held].map(
    ([{ location }, reason]) => `${location.path}:${location.line}: ${reason.replace(/[\r\n]+/g, " ")}`,
  );
  return { plan, plannedFrom, held: lines };
}
