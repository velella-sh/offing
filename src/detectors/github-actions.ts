import { readdir } from "node:fs/promises";
import { resolve } from "node:path";

import { workflowCommandFindings, workflowCommandPrefix } from "./github-actions-workflow-commands.js";
import { followLocalReferences, withLocalPaths } from "./github-actions-local.js";
import type { DeprecationRule } from "../domain.js";
import { loadDataFile } from "../ebb-data.js";
import { parsePurl } from "@velella/ebb/purl";
import { DETECTOR_API_VERSION } from "../sdk.js";
import { ruleFinding } from "../rule-finding.js";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import { versContains } from "@velella/ebb/purl";
import { resolveReference, SHA_PATTERN, VERSION_PATTERN } from "./github-actions-reference.js";
import type { ResolvedReference } from "./github-actions-reference.js";
import { classifyDotnetVersion, setupDotnetVersions } from "./github-actions-dotnet.js";
import { loadImageRules } from "./container/image-lifecycle.js";
import { matrixNote } from "./github-actions-matrix.js";
import { judgeJobImages } from "./github-actions-images.js";
import { judgeRunners, runnerRuleIndex } from "./github-actions-runners.js";
import { judgeRunSteps } from "./github-actions-run-steps.js";
import { judgeSetupPython } from "./github-actions-runtime.js";
import { judgeSetupActions } from "./github-actions-setup.js";
import { classifyNodeVersion, setupNodeVersions } from "./github-actions-node.js";
import type { NodeVersionClass, SetupNodeVersion } from "./github-actions-node.js";
import type { DotnetVersionClass } from "./github-actions-dotnet.js";
import type {
  Detector,
  DetectorAnalysis,
  DetectorContext,
  DetectorFinding,
  DetectorUnclassifiedReference,
  DetectorInputs,
} from "../sdk.js";

interface GitHubActionsShaRegistry {
  schemaVersion: "ebb.github-actions-shas.v1";
  actions: Record<string, Record<string, string>>;
}

export interface ActionReference {
  action: string;
  ref: string;
  /** The trailing comment (including `#`), when present. */
  comment?: string;
  line: number;
}

const USES_PATTERN = /^\s*(?:-\s*)?uses\s*:\s*["']?([^\s#"']+)["']?(\s+#.*)?\s*$/;

export function actionRuleIndex(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]> {
  const actions = new Map<string, RegistryV2Rule[]>();
  for (const rule of rules) {
    if (rule.id.startsWith(workflowCommandPrefix)) continue;
    const { type, namespace, name, subpath } = parsePurl(rule.purl);
    if (type !== "github" || namespace === undefined) continue;
    const hint = rule["x-github-actions"]?.action;
    const action = (
      typeof hint === "string" ? hint : [namespace, name, subpath].filter(Boolean).join("/")
    ).toLowerCase();
    actions.set(action, [...(actions.get(action) ?? []), rule]);
  }
  return actions;
}

async function loadRegistry() {
  const { rules } = validateRegistryV2(await loadDataFile("registry/github-actions.json"));
  return {
    rulesByAction: actionRuleIndex(rules),
    runnerRules: runnerRuleIndex(rules),
  };
}

export async function loadShaRegistry(
  read: (path: string) => Promise<unknown> = loadDataFile,
): Promise<Map<string, ReadonlyMap<string, string>>> {
  const value = (await read("registry/github-actions-shas.json")) as GitHubActionsShaRegistry;
  if (
    value.schemaVersion !== "ebb.github-actions-shas.v1" ||
    !value.actions ||
    typeof value.actions !== "object" ||
    Array.isArray(value.actions)
  ) {
    throw new Error("Invalid GitHub Actions SHA registry");
  }

  const actions = new Map<string, ReadonlyMap<string, string>>();
  for (const [action, references] of Object.entries(value.actions)) {
    if (!action.includes("/") || !references || typeof references !== "object") {
      throw new Error(`Invalid GitHub Actions SHA registry entry for ${action}`);
    }
    const versions = new Map<string, string>();
    for (const [sha, version] of Object.entries(references)) {
      if (!SHA_PATTERN.test(sha) || !VERSION_PATTERN.test(version)) {
        throw new Error(`Invalid GitHub Actions SHA registry reference for ${action}`);
      }
      versions.set(sha.toLowerCase(), version);
    }
    actions.set(action.toLowerCase(), versions);
  }
  return actions;
}

/** The workflow files of one repository, sorted. */
export async function findWorkflowFiles(root: string): Promise<string[]> {
  const workflowDirectory = resolve(root, ".github", "workflows");

  try {
    const entries = await readdir(workflowDirectory, { withFileTypes: true });
    return entries
      .filter((entry) => entry.isFile() && /\.ya?ml$/i.test(entry.name))
      .map((entry) => resolve(workflowDirectory, entry.name))
      .sort();
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") {
      return [];
    }
    throw error;
  }
}

export function parseActionReferences(contents: string): ActionReference[] {
  const references: ActionReference[] = [];

  for (const [index, line] of contents.split(/\r?\n/).entries()) {
    const match = USES_PATTERN.exec(line);
    const target = match?.[1];
    if (!target || target.startsWith("./") || target.startsWith("docker://")) {
      continue;
    }

    const separator = target.lastIndexOf("@");
    if (separator <= 0 || separator === target.length - 1) {
      continue;
    }

    const comment = match?.[2]?.trim();
    references.push({
      action: target.slice(0, separator).toLowerCase(),
      ref: target.slice(separator + 1),
      ...(comment ? { comment } : {}),
      line: index + 1,
    });
  }

  return references;
}

/** A partial tag matches only a rule that covers the whole reported version line. */
export function matchingActionRule(rules: readonly RegistryV2Rule[], version: string): RegistryV2Rule | undefined {
  if (!VERSION_PATTERN.test(version)) return undefined;
  const parts = version.replace(/^v/, "").split(".").map(Number);
  if (parts.some((part) => !Number.isSafeInteger(part))) return undefined;
  const [major, minor, patch] = parts;
  const lowest = `${major}.${minor ?? 0}.${patch ?? 0}`;
  const highest = `${major}.${minor ?? Number.MAX_SAFE_INTEGER}.${patch ?? Number.MAX_SAFE_INTEGER}`;
  return rules.find((rule) => versContains(rule.vers, lowest) && versContains(rule.vers, highest));
}

/** A setup step whose version input is judged by one runtime's rules. */
interface SetupRuntimeInput {
  component: string;
  input: string;
  runtime: string;
  classify: (value: string) => NodeVersionClass | DotnetVersionClass;
  versions: (contents: string) => SetupNodeVersion[];
}

const SETUP_DOTNET: SetupRuntimeInput = {
  component: "actions/setup-dotnet",
  input: "dotnet-version",
  runtime: ".NET",
  classify: classifyDotnetVersion,
  versions: setupDotnetVersions,
};

const SETUP_NODE: SetupRuntimeInput = {
  component: "actions/setup-node",
  input: "node-version",
  runtime: "Node.js",
  classify: classifyNodeVersion,
  versions: setupNodeVersions,
};

/**
 * Judges the `dotnet-version` and `node-version` inputs with the runtime rules (the same reuse the `container`
 * detector makes for base images). A floating, range, or non-literal entry is unclassified, never guessed.
 */
function judgeSetupRuntime(
  { component, input, runtime, classify, versions }: SetupRuntimeInput,
  contents: string,
  path: string,
  rules: readonly RegistryV2Rule[],
  findings: DetectorFinding[],
  unclassified: DetectorUnclassifiedReference[],
): void {
  for (const entry of versions(contents)) {
    const note = matrixNote(entry.combinations);
    const skip = (reason: string) =>
      unclassified.push({
        component,
        reference: `${input}: ${entry.value}`,
        reason: `${reason}${note}`,
        location: { path, line: entry.line },
      });
    if (entry.expression) {
      skip("the version is an expression, which Offing does not evaluate");
      continue;
    }
    const version = classify(entry.value);
    if (version.kind === "unclassified") {
      skip(version.reason);
      continue;
    }
    const covers = (rule: RegistryV2Rule, value: string) => versContains(rule.vers, value);
    const rule = rules.find((item) => covers(item, version.lowest) && covers(item, version.highest));
    if (rule) {
      const summary = `${path} installs ${runtime} ${entry.value} with ${component}${note}. ${rule.summary}`;
      findings.push(ruleFinding(rule, path, entry.line, summary));
    } else if (rules.some((item) => covers(item, version.lowest) || covers(item, version.highest))) {
      skip(`"${entry.value}" is a floating release line that spans supported and unsupported versions`);
    }
  }
}

async function loadRuntimeRules(file: string, purl: string, idPrefix: string): Promise<RegistryV2Rule[]> {
  return validateRegistryV2(await loadDataFile(file)).rules.filter(
    (rule) => rule.purl === purl && rule.id.startsWith(idPrefix),
  );
}

/** A SHA-pinned reference that no comment or bundled map could resolve is reported, not judged. */
export function unresolvedShaReference(
  reference: ActionReference,
  path: string,
): DetectorUnclassifiedReference | undefined {
  if (!SHA_PATTERN.test(reference.ref)) return undefined;
  return {
    component: reference.action,
    reference: reference.ref.toLowerCase(),
    reason: reference.comment ? "invalid-version-comment" : "unknown-sha",
    location: { path, line: reference.line },
  };
}

const VERSION_SOURCE_NOTE: Record<ResolvedReference["source"], string> = {
  comment: " (VERSION from the trailing comment)",
  map: " (VERSION from the bundled SHA map)",
  tag: "",
};

/**
 * The rule one reference falls under. A rule for every version, such as an archived action, also covers a branch or an
 * unrecorded SHA, whose version cannot be read.
 */
export function judgeReference(
  rules: readonly RegistryV2Rule[],
  reference: ActionReference,
  shas: ReadonlyMap<string, string> | undefined,
): { rule: RegistryV2Rule; resolved: ResolvedReference } | undefined {
  const resolved = resolveReference(reference.ref, reference.comment, shas);
  const rule = resolved
    ? matchingActionRule(rules, resolved.version)
    : rules.find(({ vers }) => vers === "vers:semver/*");
  return rule ? { rule, resolved: resolved ?? { version: reference.ref, source: "tag" } } : undefined;
}

/** The rule's own wording, else the successors Ebb names. */
function replacementOf(rule: DeprecationRule & Pick<RegistryV2Rule, "replacements">): string | undefined {
  const successors = rule.replacements?.filter(({ kind }) => kind === "successor").map(({ name }) => name);
  return rule.replacement ?? (successors?.join(", ") || undefined);
}

export function outdatedActionFinding(
  reference: ActionReference,
  rule: DeprecationRule & Pick<RegistryV2Rule, "replacements">,
  resolved: ResolvedReference,
  path: string,
): DetectorFinding {
  const note = VERSION_SOURCE_NOTE[resolved.source].replace("VERSION", resolved.version);
  const replacement = replacementOf(rule);
  return {
    id: `${rule.id}:${path}:${reference.line}`,
    ruleId: rule.id,
    title: rule.title,
    summary: `${reference.action}@${reference.ref}${note}: ${rule.summary}`,
    severity: rule.severity,
    location: { path, line: reference.line },
    ...(replacement ? { replacement } : {}),
    ...(rule.deadline ? { deadline: rule.deadline } : {}),
    ...(rule.migration ? { migration: rule.migration } : {}),
    sources: rule.sources,
  };
}

/** Judges every `uses:` reference of one workflow with the action rules. */
function judgeActionReferences(
  contents: string,
  path: string,
  rulesByAction: ReadonlyMap<string, RegistryV2Rule[]>,
  shaRegistry: ReadonlyMap<string, ReadonlyMap<string, string>>,
  findings: DetectorFinding[],
  unclassified: DetectorUnclassifiedReference[],
): void {
  for (const reference of parseActionReferences(contents)) {
    const rules = rulesByAction.get(reference.action);
    if (!rules) continue;
    const judged = judgeReference(rules, reference, shaRegistry.get(reference.action));
    if (judged) {
      findings.push(outdatedActionFinding(reference, judged.rule, judged.resolved, path));
    } else if (!resolveReference(reference.ref, reference.comment, shaRegistry.get(reference.action))) {
      const skipped = unresolvedShaReference(reference, path);
      if (skipped) unclassified.push(skipped);
    }
  }
}

export class GitHubActionsDetector implements Detector {
  readonly apiVersion = DETECTOR_API_VERSION;
  readonly version = "8";
  readonly id = "github-actions";
  /** The files `scan` may read; conformance fails a scan that reads another. */
  readonly inputs: DetectorInputs = {
    directories: [".github/workflows"],
    fileNames: ["action.yml", "action.yaml"],
  };

  async analyze(context: DetectorContext): Promise<DetectorAnalysis> {
    const [{ rulesByAction, runnerRules }, shaRegistry, workflowFiles, nodeRules] = await Promise.all([
      loadRegistry(),
      loadShaRegistry(),
      findWorkflowFiles(context.root),
      loadRuntimeRules("registry/nodejs.json", "pkg:generic/nodejs", "nodejs.runtime."),
    ]);
    let dotnetRules: RegistryV2Rule[] | undefined;
    let pythonRules: RegistryV2Rule[] | undefined;
    const findings: DetectorFinding[] = await workflowCommandFindings(
      context.root,
      nodeRules.find(({ id }) => id === "nodejs.runtime.legacy"),
    );
    const unclassified: DetectorUnclassifiedReference[] = [];
    const imageRules = workflowFiles.length > 0 ? await loadImageRules() : undefined;

    const local = await followLocalReferences(context.root, workflowFiles);

    for (const { path, contents } of local.files) {
      if (/setup-dotnet/i.test(contents)) {
        dotnetRules ??= await loadRuntimeRules("registry/dotnet.json", "pkg:generic/dotnet", "dotnet.runtime.");
        judgeSetupRuntime(SETUP_DOTNET, contents, path, dotnetRules, findings, unclassified);
      }
      if (/setup-node/i.test(contents))
        judgeSetupRuntime(SETUP_NODE, contents, path, nodeRules, findings, unclassified);
      if (/setup-python/i.test(contents)) {
        pythonRules ??= await loadRuntimeRules("registry/python.json", "pkg:generic/python", "python.runtime.");
        judgeSetupPython(contents, path, pythonRules, findings, unclassified);
      }

      await judgeSetupActions(contents, path, findings, unclassified);
      judgeRunners(contents, path, runnerRules, findings, unclassified);

      if (imageRules) {
        judgeJobImages(contents, path, imageRules, findings, unclassified);
        await judgeRunSteps(contents, path, imageRules, findings, unclassified);
      }

      judgeActionReferences(contents, path, rulesByAction, shaRegistry, findings, unclassified);
    }

    return {
      findings: withLocalPaths(findings, local.chains),
      unclassified: [...unclassified, ...local.unclassified],
    };
  }

  async scan(context: DetectorContext): Promise<readonly DetectorFinding[]> {
    return (await this.analyze(context)).findings;
  }
}

export const githubActionsDetector = new GitHubActionsDetector();
