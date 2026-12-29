import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

import { isScalar, LineCounter, parse, parseDocument, visit } from "yaml";

import { record } from "../agent-drivers/result.js";
import { undatedReason } from "../cooldown.js";
import { loadShaRegistry } from "../detectors/github-actions.js";
import { SHA_PATTERN } from "../detectors/github-actions-reference.js";
import { type Finding, isPulledIn, type ScanResult } from "../domain.js";
import { actionBump, newestPin } from "./github-actions.js";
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
  /** Output names, lowercase. */
  outputs: Set<string>;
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
    const outputs = Object.keys(record(metadata["outputs"]) ?? {}).map((output) => output.toLowerCase());
    return { sha, inputs: new Map(inputs), outputs: new Set(outputs) };
  }
  throw new Error(`${action}@${ref} has no action.yml`);
}

interface UsedStep {
  inputs: string[];
  id?: string;
}

/** The `with` keys and `id` of every step, by the line of its `uses`. */
function usedSteps(contents: string): Map<number, UsedStep> {
  const lines = new LineCounter();
  const document = parseDocument(contents, { lineCounter: lines });
  const used = new Map<number, UsedStep>();
  visit(document, {
    Map(_, node) {
      const uses = node.get("uses", true);
      if (!isScalar(uses) || !uses.range) return;
      const inputs = record(node.get("with", true)?.toJS(document));
      const id = node.get("id");
      used.set(lines.linePos(uses.range[0]).line, {
        inputs: Object.keys(inputs ?? {}),
        ...(typeof id === "string" ? { id } : {}),
      });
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
  const files = new Map<string, { lines: string[]; used: Map<number, UsedStep> } | undefined>();
  const bumps = new Map<string, Bump & { used: string[]; findings: Finding[] }>();
  const shas = await loadShaRegistry();
  for (const finding of result.findings) {
    const { path, line } = finding.location;
    if (line === undefined || !path.startsWith(".github/workflows/")) continue;
    if (!files.has(path)) {
      const contents = await readFile(resolve(result.root, path), "utf8").catch(() => undefined);
      files.set(path, contents === undefined ? undefined : { lines: contents.split("\n"), used: usedSteps(contents) });
    }
    const file = files.get(path);
    const bump = file && actionBump(finding, file.lines[line - 1] ?? "", shas);
    const used = file?.used.get(line)?.inputs;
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

interface Swaps {
  /** Each finding that may be swapped, with the successor reference to write. */
  ready: Map<Finding, string>;
  held: Map<Finding, string>;
  warnings: Comparison["warnings"];
}

/** Why the successor cannot stand in for the step, or undefined when every input and output it uses carries over. */
function swapRefusal(step: UsedStep, contents: string, next: ActionMetadata): string | undefined {
  // With nothing passed, no input shows that the successor does the same work.
  if (step.inputs.length === 0) return "the step passes no inputs, so nothing shows that the two are equivalent";
  const passed = new Set(step.inputs.map((name) => name.toLowerCase()));
  const unknown = step.inputs.filter((name) => !next.inputs.has(name.toLowerCase()));
  if (unknown.length) return `it has no input ${unknown.map((name) => `"${name}"`).join(", ")}`;
  const missing = [...next.inputs]
    .filter(
      ([name, input]) => text(input, "required") === "true" && input["default"] === undefined && !passed.has(name),
    )
    .map(([name]) => `"${name}"`);
  if (missing.length) return `it requires input ${missing.join(", ")}, which the step does not pass`;
  if (!step.id) return undefined;
  const id = step.id.replace(/[^\w-]/g, "");
  const read = [...contents.matchAll(new RegExp(`steps\\.${id}\\.outputs(?:\\.([\\w-]+)|\\b)`, "g"))];
  const gone = read.filter(([, name]) => !name || !next.outputs.has(name.toLowerCase()));
  return gone.length ? "the workflow reads an output of this step that it does not declare" : undefined;
}

/** The successor reference to write over the step on `line`, or why the step keeps its action. */
async function judgeSuccessor(
  { contents, line, successor }: { contents: string; line: number; successor: string },
  shas: ReadonlyMap<string, ReadonlyMap<string, string>>,
  source: ActionSource,
): Promise<{ ref: string; note: string } | { stays: string } | undefined> {
  const uses = /uses\s*:\s*["']?([^\s#"'@]+)@([^\s#"']+)/.exec(contents.split("\n")[line - 1] ?? "");
  const step = contents ? usedSteps(contents).get(line) : undefined;
  const [, action, from] = uses ?? [];
  if (!action || !from || !step) return undefined;
  const release = newestPin(shas.get(successor.toLowerCase()));
  if (!release)
    return {
      stays: `${action} stays: no single successor with a recorded release is known for it (Ebb names ${successor}).`,
    };
  const [sha, tag] = release;
  try {
    const refusal = swapRefusal(step, contents, await actionMetadata(source, successor, sha));
    if (refusal) return { stays: `${action} stays: ${successor}@${tag} cannot take over, because ${refusal}.` };
  } catch (error) {
    const cause = error instanceof Error ? error.message : String(error);
    return { stays: `${action} stays: the inputs of ${successor}@${tag} were not compared (${cause}).` };
  }
  const version = SHA_PATTERN.test(from) ? `${sha} # ${tag}` : tag.split(".")[0];
  return {
    ref: `${successor}@${version}`,
    note: `${action} is replaced with ${successor}, which Ebb names as its successor. The inputs and outputs this step uses exist in action.yml of ${tag}; check the behavior before merging.`,
  };
}

/**
 * Finds the archived actions whose successor, as Ebb names it, can replace them: it is the only successor, and the
 * `action.yml` of its newest recorded release declares every input and output the step uses.
 */
async function compareSuccessors(result: ScanResult, source: ActionSource): Promise<Swaps> {
  const swaps: Swaps = { ready: new Map(), held: new Map(), warnings: [] };
  const archived = result.findings.filter(
    (finding) => finding.ruleId.startsWith("github-actions.archived.") && finding.replacement && !isPulledIn(finding),
  );
  if (archived.length === 0 || (await undatedReason(result.root, "A newer action release"))) return swaps;
  const shas = await loadShaRegistry();
  for (const finding of archived) {
    const { path, line } = finding.location;
    if (line === undefined || !path.startsWith(".github/workflows/")) continue;
    const contents = await readFile(resolve(result.root, path), "utf8").catch(() => "");
    const judged = await judgeSuccessor({ contents, line, successor: finding.replacement ?? "" }, shas, source);
    if (!judged) continue;
    if ("stays" in judged) swaps.held.set(finding, judged.stays);
    else {
      swaps.ready.set(finding, judged.ref);
      swaps.warnings.push({ path, text: `${path}:${line}: ${judged.note}` });
    }
  }
  return swaps;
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
  const bumps = await compareBumps(result, source);
  const swaps = await compareSuccessors(result, source);
  const held = new Map([...bumps.held, ...swaps.held]);
  const findings = result.findings
    .filter((finding) => !held.has(finding))
    .map((finding) => {
      const replacement = swaps.ready.get(finding);
      return replacement ? { ...finding, replacement } : finding;
    });
  const plannedFrom = { ...result, findings };
  const plan = await planFixReport(plannedFrom, available);
  addHeld(plan, held);
  addWarnings(plan, [...bumps.warnings, ...swaps.warnings]);
  // An input name comes from the workflow, so a line break must not reach the log as a workflow command.
  const lines = [...held].map(
    ([{ location }, reason]) => `${location.path}:${location.line}: ${reason.replace(/[\r\n]+/g, " ")}`,
  );
  return { plan, plannedFrom, held: lines };
}
