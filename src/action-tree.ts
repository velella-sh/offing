import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import { parse } from "yaml";

import { record } from "./agent-drivers/result.js";
import {
  actionRuleIndex,
  findWorkflowFiles,
  loadShaRegistry,
  matchingActionRule,
  outdatedActionFinding,
  parseActionReferences,
  type ActionReference,
} from "./detectors/github-actions.js";
import { followLocalReferences } from "./detectors/github-actions-local.js";
import { resolveReference, SHA_PATTERN } from "./detectors/github-actions-reference.js";
import { actionRuntimeFinding } from "./detectors/github-actions-runtime.js";
import { loadDataFile } from "./ebb-data.js";
import { apiGet, type ActionSource } from "./fix/action-inputs.js";
import { defaultScanCacheDirectory } from "./scan-cache.js";
import type { Detector, DetectorContext, DetectorFinding, DetectorUnclassifiedReference } from "./sdk.js";

export interface ActionTreeSource extends ActionSource {
  noCache?: boolean;
  cacheDirectory?: string;
}

/** GitHub itself stops composite actions at this nesting depth. */
const MAX_DEPTH = 10;
/** Distinct actions read in one scan, cached or not, so a warm cache gives the same result as a cold one. */
const MAX_ACTIONS = 200;
/** Workflow and action.yml text is untrusted and ends up in a request path. */
const SEGMENT = /^(?!\.{1,2}$)[\w.-]+$/;
const REF = /^(?!.*\.\.)[\w./+-]+$/;

/** A reason the tree stops at one reference; the scan reports it and goes on. */
class NotFollowed extends Error {}

async function commit(source: ActionSource, repository: string, ref: string): Promise<string> {
  if (SHA_PATTERN.test(ref)) return ref.toLowerCase();
  const sha = (await apiGet(source, `/repos/${repository}/commits/${ref}`))?.["sha"];
  if (typeof sha !== "string" || !SHA_PATTERN.test(sha)) throw new NotFollowed("the ref names no readable commit");
  return sha;
}

/** `action.yml` by commit: a SHA never changes, so the cached file never goes stale. */
async function download(source: ActionTreeSource, repository: string, folder: string[], sha: string): Promise<string> {
  const directory = join(source.cacheDirectory ?? defaultScanCacheDirectory(), "action-tree");
  const entry = join(
    directory,
    createHash("sha256")
      .update([repository, ...folder, sha].join("/"))
      .digest("hex"),
  );
  const cached = source.noCache ? undefined : await readFile(entry, "utf8").catch(() => undefined);
  if (cached !== undefined) return cached;
  for (const name of ["action.yml", "action.yaml"]) {
    const file = await apiGet(source, `/repos/${repository}/contents/${[...folder, name].join("/")}?ref=${sha}`);
    const content = file?.["content"];
    if (typeof content !== "string") continue;
    const text = Buffer.from(content, "base64").toString("utf8");
    // A cache that cannot be written costs a second download, not the scan.
    await mkdir(directory, { recursive: true })
      .then(() => writeFile(entry, text))
      .catch(() => undefined);
    return text;
  }
  throw new NotFollowed("no readable action.yml");
}

/** The pending or finished value of `key`, made once. */
function once(values: Map<string, Promise<string>>, key: string, make: () => Promise<string>): Promise<string> {
  const known = values.get(key);
  if (known) return known;
  const value = make();
  values.set(key, value);
  return value;
}

type Reader = (reference: ActionReference) => Promise<{ key: string; text: string }>;

function metadataReader(source: ActionTreeSource): Reader {
  const commits = new Map<string, Promise<string>>();
  const files = new Map<string, Promise<string>>();
  return async ({ action, ref }) => {
    const [owner = "", repo = "", ...folder] = action.split("/");
    if (![owner, repo, ...folder].every((part) => SEGMENT.test(part)) || !REF.test(ref))
      throw new NotFollowed("not an action reference Offing can request");
    if (/\.ya?ml$/i.test(folder.at(-1) ?? "")) throw new NotFollowed("reusable workflows are not followed");
    const repository = `${owner}/${repo}`;
    const sha = await once(commits, `${repository}@${ref}`, () => commit(source, repository, ref));
    const key = [repository, ...folder, sha].join("/");
    if (!files.has(key) && files.size >= MAX_ACTIONS)
      throw new NotFollowed(`the limit of ${MAX_ACTIONS} actions was reached`);
    return {
      key,
      text: await once(files, key, () => download(source, repository, folder, sha)),
    };
  };
}

function runsUsing(text: string): unknown {
  try {
    return record(record(parse(text))?.["runs"])?.["using"];
  } catch {
    throw new NotFollowed("action.yml is not readable YAML");
  }
}

interface Rules {
  actions: ReturnType<typeof actionRuleIndex>;
  all: RegistryV2Rule[];
  shas: Awaited<ReturnType<typeof loadShaRegistry>>;
  nodeLegacy: RegistryV2Rule | undefined;
}

/** One reference on the way down from a workflow line, with the chain that leads to it. */
interface Step {
  reference: ActionReference;
  chain: string[];
  /** The local references that lead to the file the chain starts in. */
  prefix: string[];
  path: string;
  line: number;
}

/** A nested reference judged by the action rules; a direct one is the base detector's. */
function outdatedNested({ reference, chain, prefix, path, line }: Step, rules: Rules): DetectorFinding | undefined {
  const own = chain.length > 1 ? rules.actions.get(reference.action) : undefined;
  if (!own) return undefined;
  const resolved = resolveReference(reference.ref, reference.comment, rules.shas.get(reference.action));
  const matched = resolved && matchingActionRule(own, resolved.version);
  if (!resolved || !matched) return undefined;
  const finding = outdatedActionFinding({ ...reference, line }, matched, resolved, path);
  return {
    ...finding,
    id: `${finding.id}:${chain.join(" > ")}`,
    dependencyPath: [...prefix, ...chain],
  };
}

function retiredRuntime(
  { reference, chain, prefix, path, line }: Step,
  text: string,
  rules: Rules,
): DetectorFinding | undefined {
  const runtime = actionRuntimeFinding(text, path, rules.nodeLegacy, rules.all);
  if (!runtime) return undefined;
  return {
    ...runtime,
    id: `${runtime.ruleId}:${path}:${line}:${chain.join(" > ")}`,
    summary: `${reference.action}@${reference.ref} runs on the retired GitHub Actions JavaScript runtime ${String(runsUsing(text))}.`,
    location: { path, line },
    dependencyPath: [...prefix, ...chain],
  };
}

interface Tree {
  findings: DetectorFinding[];
  unclassified: DetectorUnclassifiedReference[];
}

function notFollowed({ reference, chain, path, line }: Step, reason: string): DetectorUnclassifiedReference {
  return {
    component: reference.action,
    reference: reference.ref,
    reason: chain.length > 1 ? `${reason} (used through ${chain.join(" > ")})` : reason,
    location: { path, line },
  };
}

/** The steps inside a composite action, one level further down. */
function children(step: Step, text: string, tree: Tree): Step[] {
  if (runsUsing(text) !== "composite") return [];
  const next = parseActionReferences(text);
  if (next.length > 0 && step.chain.length > MAX_DEPTH) {
    tree.unclassified.push(notFollowed(step, `its actions are nested more than ${MAX_DEPTH} deep`));
    return [];
  }
  return next.map((reference) => ({
    ...step,
    reference,
    chain: [...step.chain, `${reference.action}@${reference.ref}`],
  }));
}

/** Walks one workflow line breadth first, so the chain shown for an action is its shortest one. */
async function walk(first: Step, judged: boolean, read: Reader, rules: Rules, tree: Tree): Promise<void> {
  const seen = new Set<string>();
  const queue = [first];
  for (const step of queue) {
    const outdated = outdatedNested(step, rules);
    if (outdated) tree.findings.push(outdated);
    try {
      const { key, text } = await read(step.reference);
      if (seen.has(key)) continue;
      seen.add(key);
      const flagged = outdated !== undefined || (judged && step === first);
      const runtime = flagged ? undefined : retiredRuntime(step, text, rules);
      if (runtime) tree.findings.push(runtime);
      queue.push(...children(step, text, tree));
    } catch (error) {
      if (!(error instanceof NotFollowed)) throw error;
      tree.unclassified.push(notFollowed(step, error.message));
    }
  }
}

async function loadRules(): Promise<Rules> {
  const [actions, shas, nodejs] = await Promise.all([
    loadDataFile("registry/github-actions.json").then(validateRegistryV2),
    loadShaRegistry(),
    loadDataFile("registry/nodejs.json").then(validateRegistryV2),
  ]);
  return {
    actions: actionRuleIndex(actions.rules),
    all: actions.rules,
    shas,
    nodeLegacy: nodejs.rules.find(({ id }) => id === "nodejs.runtime.legacy"),
  };
}

/**
 * Follows every action a workflow or local action uses into the actions it uses, and judges them with the same
 * action and runtime rules. A finding sits on the line that brings the action in; `dependencyPath` is the chain.
 */
async function actionTree(context: DetectorContext, source: ActionTreeSource, direct: readonly DetectorFinding[]) {
  const [rules, workflows] = await Promise.all([loadRules(), findWorkflowFiles(context.root)]);
  const read = metadataReader(source);
  const judged = new Set(direct.map(({ location }) => `${location.path}:${location.line}`));
  const tree: Tree = { findings: [], unclassified: [] };
  const local = await followLocalReferences(context.root, workflows);
  for (const { path, contents } of local.files) {
    const prefix = local.chains.get(path) ?? [];
    for (const reference of parseActionReferences(contents)) {
      const step = {
        reference,
        chain: [`${reference.action}@${reference.ref}`],
        prefix,
        path,
        line: reference.line,
      };
      await walk(step, judged.has(`${path}:${reference.line}`), read, rules, tree);
    }
  }
  return tree;
}

/** The GitHub Actions detector plus the nested actions. It lives outside `detectors/`, which stay offline. */
export function actionTreeDetector(base: Detector, source: ActionTreeSource): Detector {
  return {
    apiVersion: base.apiVersion,
    id: base.id,
    scan: async (context) => base.scan(context),
    async analyze(context) {
      const own = (await base.analyze?.(context)) ?? {
        findings: await base.scan(context),
        unclassified: [],
      };
      const tree = await actionTree(context, source, own.findings);
      return {
        findings: [...own.findings, ...tree.findings],
        unclassified: [...(own.unclassified ?? []), ...tree.unclassified],
      };
    },
  };
}
