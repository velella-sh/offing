import { defineCodemod } from "./kit/define.js";
import { planHelmChartReplacements } from "./helm-chart.js";
import { readFile } from "node:fs/promises";
import { isAbsolute, relative, resolve } from "node:path";

import { parseDocument } from "yaml";

import { looksLikeHelmTemplateOutput } from "../detectors/kubernetes/index.js";
import { parseTemplate, visibleTemplateLines } from "../detectors/kubernetes/parse-helm.js";
import { patchFor } from "./codemods/shared/edits.js";
import type { Edit } from "./codemods/shared/edits.js";
import { readManifest, structuralApi, structuralEdits } from "./codemods/shared/kubernetes-schema.js";
import type { StructuralApi } from "./codemods/shared/kubernetes-schema.js";
import { splitApiVersion } from "../detectors/kubernetes/api-version.js";
import type { Finding, ScanResult } from "../domain.js";
import type { Refuse } from "./types.js";

/**
 * The removed `apiVersion` values the Kubernetes deprecation guide moves with no schema change,
 * by group/kind: the new API holds the same object, so rewriting the line is the whole migration.
 * Migrations with renamed, added, or reinterpreted fields use a structural codemod.
 * This table lists the cases that need only the literal API version change.
 * Source:
 * https://kubernetes.io/docs/reference/using-api/deprecation-guide/
 */
const API_VERSIONS: Record<string, Record<string, string>> = {
  "apiregistration.k8s.io/APIService": { "apiregistration.k8s.io/v1beta1": "apiregistration.k8s.io/v1" },
  "authentication.k8s.io/TokenReview": { "authentication.k8s.io/v1beta1": "authentication.k8s.io/v1" },
  "batch/CronJob": { "batch/v1beta1": "batch/v1" },
  "coordination.k8s.io/Lease": { "coordination.k8s.io/v1beta1": "coordination.k8s.io/v1" },
  "extensions/NetworkPolicy": { "extensions/v1beta1": "networking.k8s.io/v1" },
  "flowcontrol.apiserver.k8s.io/FlowSchema": {
    "flowcontrol.apiserver.k8s.io/v1beta1": "flowcontrol.apiserver.k8s.io/v1",
    "flowcontrol.apiserver.k8s.io/v1beta2": "flowcontrol.apiserver.k8s.io/v1",
    "flowcontrol.apiserver.k8s.io/v1beta3": "flowcontrol.apiserver.k8s.io/v1",
  },
  "networking.k8s.io/IngressClass": { "networking.k8s.io/v1beta1": "networking.k8s.io/v1" },
  "node.k8s.io/RuntimeClass": { "node.k8s.io/v1beta1": "node.k8s.io/v1" },
  "rbac.authorization.k8s.io/ClusterRole": { "rbac.authorization.k8s.io/v1beta1": "rbac.authorization.k8s.io/v1" },
  "rbac.authorization.k8s.io/ClusterRoleBinding": {
    "rbac.authorization.k8s.io/v1beta1": "rbac.authorization.k8s.io/v1",
  },
  "rbac.authorization.k8s.io/Role": { "rbac.authorization.k8s.io/v1beta1": "rbac.authorization.k8s.io/v1" },
  "rbac.authorization.k8s.io/RoleBinding": { "rbac.authorization.k8s.io/v1beta1": "rbac.authorization.k8s.io/v1" },
  "scheduling.k8s.io/PriorityClass": { "scheduling.k8s.io/v1beta1": "scheduling.k8s.io/v1" },
  "storage.k8s.io/CSIDriver": { "storage.k8s.io/v1beta1": "storage.k8s.io/v1" },
  "storage.k8s.io/CSINode": { "storage.k8s.io/v1beta1": "storage.k8s.io/v1" },
  "storage.k8s.io/CSIStorageCapacity": { "storage.k8s.io/v1beta1": "storage.k8s.io/v1" },
  "storage.k8s.io/StorageClass": { "storage.k8s.io/v1beta1": "storage.k8s.io/v1" },
  "storage.k8s.io/VolumeAttachment": { "storage.k8s.io/v1beta1": "storage.k8s.io/v1" },
};

const API_VERSION_LINE = /^(\s*(?:-\s*)?apiVersion\s*:\s*["']?)([^\s#"']+)(.*)$/;
const DECLARATION = /^.* declares (\S+) (\S+)\. /;

function rewriteTarget(finding: Finding): ApiEdit | undefined {
  const match = DECLARATION.exec(finding.summary);
  if (!match) return undefined;
  const from = match[1];
  if (from === undefined) return undefined;
  const parts = splitApiVersion(from);
  const kind = match[2] ?? "";
  const structural = structuralApi(from, kind);
  if (structural) return { from, to: structural.to, structural };
  const to = parts && API_VERSIONS[`${parts.group}/${kind}`]?.[from];
  return to ? { from, to } : undefined;
}

interface ApiEdit {
  from: string;
  to: string;
  structural?: StructuralApi;
}

interface Targets {
  lines: Map<number, ApiEdit>;
  findings: Finding[];
}

const isChartFinding = (finding: Finding): boolean => finding.ruleId.startsWith("kubernetes.helm-chart.");

function collectTargets(result: ScanResult, refuse: Refuse | undefined): Map<string, Targets> {
  const targets = new Map<string, Targets>();
  for (const finding of result.findings) {
    if (finding.detector !== "kubernetes" || isChartFinding(finding)) continue;
    if (finding.location.line === undefined) {
      refuse?.(finding, "The finding names no line to rewrite.");
      continue;
    }
    const edit = rewriteTarget(finding);
    if (!edit) {
      refuse?.(finding, refusedReason(finding));
      continue;
    }
    if (edit.structural && !finding.replacement?.startsWith(`${edit.to} ${edit.structural.kind},`)) {
      refuse?.(finding, "The rule no longer names the expected Kubernetes replacement.");
      continue;
    }
    const entry: Targets = targets.get(finding.location.path) ?? { lines: new Map(), findings: [] };
    entry.lines.set(finding.location.line, edit);
    entry.findings.push(finding);
    targets.set(finding.location.path, entry);
  }
  return targets;
}

/** Rewrites literal API versions and the supported structural migrations of declared Kubernetes resources. */
export const kubernetesApiVersionFixer = defineCodemod({
  id: "kubernetes",
  rules: [{ id: "*", detector: "kubernetes" }],
  async plan(result, refuse) {
    const targets = collectTargets(result, refuse);

    const chartFindings = result.findings.filter(isChartFinding);
    const patches = await planHelmChartReplacements({ ...result, findings: chartFindings }, refuse);
    for (const [path, { lines, findings }] of [...targets].sort(([a], [b]) => a.localeCompare(b))) {
      const decline = (reason: string) => {
        for (const finding of findings) refuse?.(finding, reason);
      };
      const absolute = resolve(result.root, path);
      const inside = relative(resolve(result.root), absolute);
      if (inside.startsWith("..") || isAbsolute(inside)) {
        decline("The path resolves outside the repository.");
        continue;
      }
      const before = await readFile(absolute, "utf8").catch(() => undefined);
      if (before === undefined) {
        decline("The manifest could not be read.");
        continue;
      }
      if (!before.endsWith("\n")) {
        decline("The manifest does not end with a newline.");
        continue;
      }
      const patch = patchFor(
        path,
        before,
        apiEdits(before, path, lines, findings, refuse),
        [...lines.values()].some(({ structural }) => structural),
      );
      if (patch) patches.push(patch);
    }
    return patches;
  },
});

function apiEdits(
  before: string,
  path: string,
  targets: ReadonlyMap<number, ApiEdit>,
  findings: readonly Finding[],
  refuse: Refuse | undefined,
): Edit[] {
  const helm = !looksLikeHelmTemplateOutput(before) && (before.includes("{{") || path.split("/").includes("templates"));
  const template = helm ? parseTemplate(before) : [];
  const manifest =
    !helm && [...targets.values()].some(({ structural }) => structural) ? readManifest(before) : undefined;
  const edits: Edit[] = [];
  let offset = 0;
  for (const [index, line] of before.split("\n").entries()) {
    const edit = targets.get(index + 1);
    if (edit) {
      const changed = apiLineEdits(edit, line, index + 1, offset, helm, template, manifest, before);
      if (typeof changed === "string") {
        for (const finding of findings.filter(({ location }) => location.line === index + 1))
          refuse?.(finding, changed);
      } else edits.push(...changed);
    }
    offset += line.length + 1;
  }
  return edits;
}

function apiLineEdits(
  edit: ApiEdit,
  line: string,
  number: number,
  offset: number,
  helm: boolean,
  template: ReturnType<typeof parseTemplate>,
  manifest: ReturnType<typeof readManifest> | undefined,
  contents: string,
): Edit[] | string {
  const match = API_VERSION_LINE.exec(line);
  if (!match) return "The line is not an `apiVersion` declaration.";
  if (match[2] !== edit.from) return "The line no longer carries the API version the finding names.";
  if (helm && (line.includes("{{") || !template.some(({ line, value }) => line === number && value === edit.from)))
    return "The Helm apiVersion is not an unambiguous literal declaration.";
  if (helm && edit.structural) {
    const helmReason = helmStructuralReason(contents, number, edit.structural, template);
    if (helmReason !== undefined) return helmReason;
  }
  const schema = edit.structural && manifest ? structuralEdits(manifest, number, edit.structural) : [];
  if (typeof schema === "string") return schema;
  const start = offset + (match[1]?.length ?? 0);
  return [{ start, end: start + edit.from.length, replacement: edit.to }, ...schema];
}

/** Why a structural Kubernetes edit cannot be applied to a Helm template, or undefined when it can. */
function helmStructuralReason(
  before: string,
  number: number,
  structural: NonNullable<ApiEdit["structural"]>,
  template: ReturnType<typeof parseTemplate>,
): string | undefined {
  if (structural.kind !== "PodDisruptionBudget")
    return "The Helm resource needs a spec migration. Review the migration packet.";
  const declaration = template.find((item) => item.line === number);
  if (declaration?.resource !== structural.kind) return "The Helm resource kind does not match the finding.";
  return helmSelectorNonEmpty(before, number, declaration.kindLine)
    ? undefined
    : "An empty or ambiguous PodDisruptionBudget selector can select every pod in policy/v1. Review the migration packet.";
}

/** True when the template keeps a literal or templated, non-empty selector under its top-level spec. */
function helmSelectorNonEmpty(contents: string, apiLine: number, kindLine: number): boolean {
  const lines = visibleTemplateLines(contents);
  if (!lines) return false;
  const earliest = Math.min(apiLine, kindLine);
  const start = previousDocument(lines, earliest - 2);
  const end = nextDocument(lines, Math.max(apiLine, kindLine));
  const spec = findSpec(lines, start, end);
  if (spec === undefined) return false;
  let found = false;
  for (let index = spec + 1; index < end; index++) {
    const line = lines[index] ?? "";
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("#") || trimmed.startsWith("{{")) continue;
    const indent = leadingSpaces(line);
    if (indent === 0) break;
    const selector = /^(\s*)selector:\s*(.*)$/.exec(line);
    if (!selector) continue;
    found = true;
    const rest = (selector[2] ?? "").replace(/#.*$/, "").trim();
    const nonEmpty = rest === "" ? selectorHasEntry(lines, index, indent, end) : inlineSelectorNonEmpty(rest);
    if (!nonEmpty) return false;
  }
  return found;
}

function previousDocument(lines: readonly string[], before: number): number {
  for (let index = before; index >= 0; index--) if (/^---(?:\s+#.*|\s*)$/.test(lines[index] ?? "")) return index + 1;
  return 0;
}

function nextDocument(lines: readonly string[], start: number): number {
  for (let index = start; index < lines.length; index++)
    if (/^---(?:\s+#.*|\s*)$/.test(lines[index] ?? "")) return index;
  return lines.length;
}

function findSpec(lines: readonly string[], start: number, end: number): number | undefined {
  for (let index = start; index < end; index++) if (/^spec:\s*(?:#.*)?$/.test(lines[index] ?? "")) return index;
  return undefined;
}

/** A one-line flow selector is accepted only when its YAML map has a non-empty selector field. */
function inlineSelectorNonEmpty(rest: string): boolean {
  if (rest.includes("{{")) return false;
  const value = parseFlowValue(rest);
  if (!isRecord(value)) return false;
  const labels = value.matchLabels;
  const expressions = value.matchExpressions;
  return (
    (isRecord(labels) && Object.keys(labels).length > 0) ||
    (Array.isArray(expressions) && expressions.some((item) => !isEmptyValue(item)))
  );
}

function parseFlowValue(value: string): unknown {
  try {
    const document = parseDocument(value, { merge: true, prettyErrors: false });
    if (document.errors.length > 0) return undefined;
    return document.toJS();
  } catch {
    return undefined;
  }
}

interface SelectorField {
  indent: number;
  hasEntry: boolean;
}

type SelectorStep = { kind: "continue"; field?: SelectorField } | { kind: "break" } | { kind: "non-empty" };

function selectorHasEntry(lines: readonly string[], selector: number, indent: number, end: number): boolean {
  let field: SelectorField | undefined;
  for (let index = selector + 1; index < end; index++) {
    const line = lines[index] ?? "";
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("#")) continue;
    if (trimmed.startsWith("{{") && isSelectorControl(trimmed)) return false;
    const step = selectorStep(line, trimmed, indent, field);
    if (step.kind === "break") break;
    if (step.kind === "non-empty") return true;
    field = step.field;
  }
  return field?.hasEntry ?? false;
}

function selectorStep(line: string, trimmed: string, indent: number, field: SelectorField | undefined): SelectorStep {
  if (trimmed.startsWith("{{")) {
    const owner = templateFieldOwner(line, trimmed, field);
    if (owner) owner.hasEntry = true;
    return { kind: "continue", ...(field ? { field } : {}) };
  }
  const lineIndent = leadingSpaces(line);
  if (lineIndent <= indent) return { kind: "break" };
  if (field && belongsToField(field, lineIndent, trimmed)) {
    if (isNonEmptyYamlEntry(trimmed)) field.hasEntry = true;
    return { kind: "continue", field };
  }
  if (field?.hasEntry) return { kind: "non-empty" };
  const key = /^(matchLabels|matchExpressions)\s*:\s*(.*)$/.exec(trimmed);
  if (!key) return { kind: "continue" };
  const rest = (key[2] ?? "").replace(/#.*$/, "").trim();
  const hasEntry =
    rest === "" ? false : rest.includes("{{") ? templateValueInside(rest, lineIndent) : isNonEmptyYamlEntry(rest);
  return {
    kind: "continue",
    field: { indent: lineIndent, hasEntry },
  };
}

function belongsToField(field: SelectorField, lineIndent: number, trimmed: string): boolean {
  return lineIndent > field.indent || (lineIndent === field.indent && trimmed.startsWith("-"));
}

/** Template control or comment actions do not write a selector entry; value actions such as `include` do. */
function templateFieldOwner(
  line: string,
  trimmed: string,
  field: SelectorField | undefined,
): SelectorField | undefined {
  if (!field || isTemplateDirective(trimmed)) return undefined;
  const explicit = templateIndent(trimmed);
  if (explicit !== undefined) return explicit > field.indent ? field : undefined;
  return leadingSpaces(line) > field.indent ? field : undefined;
}

function templateValueInside(value: string, fieldIndent: number): boolean {
  if (isTemplateDirective(value)) return false;
  const indent = templateIndent(value);
  return indent === undefined || indent > fieldIndent;
}

function templateIndent(value: string): number | undefined {
  const match = /\b(?:n?indent)\s+(\d+)\b/.exec(value)?.[1];
  return match === undefined ? undefined : Number(match);
}

function isTemplateDirective(trimmed: string): boolean {
  return /^\{\{-?\s*(?:(?:if|else|with|range|end|define|block|break|continue)\b|\/\*|\$[\w.]+(?:\s*)?:?=)/.test(
    trimmed,
  );
}

/** Branching inside a selector means another branch could render an empty selector. */
function isSelectorControl(trimmed: string): boolean {
  return /^\{\{-?\s*(?:if|else|with|range)\b/.test(trimmed);
}

/** A YAML value has selector entries unless it is an empty, scalar, or empty-merge value. */
function isNonEmptyYamlEntry(value: string): boolean {
  if (value.includes("{{")) return !isTemplateDirective(value);
  return hasYamlEntries(parseFlowValue(value));
}

function hasYamlEntries(value: unknown): boolean {
  if (Array.isArray(value)) return value.some((item) => !isEmptyValue(item));
  return isRecord(value) && Object.keys(value).length > 0;
}

function isEmptyValue(value: unknown): boolean {
  if (Array.isArray(value)) return value.length === 0;
  if (isRecord(value)) return Object.keys(value).length === 0;
  return value === null || value === undefined || value === "";
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function leadingSpaces(line: string): number {
  return /^\s*/.exec(line)?.[0]?.length ?? 0;
}

/** Why the finding names no safe rewrite, decided from the finding itself. */
function refusedReason(finding: Finding): string {
  if (finding.ruleId.startsWith("kubernetes.helm"))
    return "Offing does not move a chart to another repository. Choose a maintained repository by hand.";
  const match = DECLARATION.exec(finding.summary);
  const from = match?.[1];
  if (from === undefined) return "The finding does not name the declaration's API version.";
  const kind = match?.[2];
  if (kind === "PodSecurityPolicy")
    return "PodSecurityPolicy has no equivalent API version. Review the migration packet for Pod Security Admission.";
  if (kind === "CustomResourceDefinition" && from === "apiextensions.k8s.io/v1beta1")
    return "CustomResourceDefinition v1 requires a structural schema. Review the migration packet.";
  const parts = splitApiVersion(from);
  if (!parts) return "The finding's API version could not be parsed.";
  return "The replacement needs a spec change, not only an `apiVersion` rewrite.";
}
