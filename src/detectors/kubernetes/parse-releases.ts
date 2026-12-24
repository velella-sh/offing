import { LineCounter, isMap, isSeq, parseAllDocuments } from "yaml";
import type { YAMLMap } from "yaml";

import { MAXIMUM_DEPENDENCIES, MAXIMUM_DOCUMENTS, scalarField, templatedField } from "./parse-helm.js";
import type { ChartDependencyDeclaration, ChartUnclassifiedReference } from "./parse-helm.js";

/**
 * Reads the charts a repository installs without listing them in `Chart.yaml`: helmfile `releases` and Argo CD
 * `Application` and `ApplicationSet` sources. Each becomes the same declaration a chart dependency does, with the
 * line of its `chart` field. Templates are never evaluated.
 */

export interface ReleaseParseResult {
  dependencies: ChartDependencyDeclaration[];
  unclassified: ChartUnclassifiedReference[];
}

type Field = { value: string; line: number } | undefined;

function add(result: ReleaseParseResult, chart: Field, version: Field, repository: Field): void {
  if (!chart || result.dependencies.length + result.unclassified.length >= MAXIMUM_DEPENDENCIES) return;
  const templated = templatedField([chart, version, repository]);
  if (templated) {
    result.unclassified.push({
      ...templated,
      reason: "the field is a template action, which Offing does not evaluate",
    });
    return;
  }
  result.dependencies.push({
    kind: "dependency",
    name: chart.value,
    version: version?.value,
    repository: repository?.value,
    line: chart.line,
  });
}

function maps(node: unknown): YAMLMap[] {
  if (isMap(node)) return [node];
  return isSeq(node) ? node.items.filter((item): item is YAMLMap => isMap(item)) : [];
}

function child(node: unknown, key: string): unknown {
  return isMap(node) ? node.get(key, true) : undefined;
}

/** The documents that parse, and whether any did not. */
function documents(contents: string, lines: LineCounter): { roots: YAMLMap[]; broken: boolean } {
  const parsed = parseAllDocuments(contents, { lineCounter: lines, merge: false });
  if (!Array.isArray(parsed)) return { roots: [], broken: false };
  const read = parsed.slice(0, MAXIMUM_DOCUMENTS);
  return {
    roots: read.flatMap((document) => (document.errors.length === 0 ? maps(document.contents) : [])),
    broken: read.some((document) => document.errors.length > 0),
  };
}

function argoSources(root: YAMLMap, lines: LineCounter): unknown[] {
  if (!scalarField(root.get("apiVersion", true), lines)?.value.startsWith("argoproj.io/")) return [];
  const kind = scalarField(root.get("kind", true), lines)?.value;
  if (kind !== "Application" && kind !== "ApplicationSet") return [];
  const spec = root.get("spec", true);
  const source = kind === "Application" ? spec : child(child(spec, "template"), "spec");
  return [...maps(child(source, "source")), ...maps(child(source, "sources"))];
}

/** Charts that Argo CD installs from a Helm repository. */
export function parseArgo(contents: string): ReleaseParseResult {
  const result: ReleaseParseResult = { dependencies: [], unclassified: [] };
  const lines = new LineCounter();
  for (const root of documents(contents, lines).roots) {
    for (const source of argoSources(root, lines)) {
      add(
        result,
        scalarField(child(source, "chart"), lines),
        scalarField(child(source, "targetRevision"), lines),
        scalarField(child(source, "repoURL"), lines),
      );
    }
  }
  return result;
}

/** The repository URL of each name the helmfile declares. */
function repositories(roots: readonly YAMLMap[], lines: LineCounter): Map<string, { value: string; line: number }> {
  const found = new Map<string, { value: string; line: number }>();
  for (const entry of roots.flatMap((root) => maps(root.get("repositories", true)))) {
    const name = scalarField(entry.get("name", true), lines);
    const url = scalarField(entry.get("url", true), lines);
    if (name && url) found.set(name.value, url);
  }
  return found;
}

/** Charts that helmfile installs as `<repository name>/<chart>`; local paths and OCI references are not read. */
export function parseHelmfile(contents: string): ReleaseParseResult {
  const result: ReleaseParseResult = { dependencies: [], unclassified: [] };
  const lines = new LineCounter();
  const { roots, broken } = documents(contents, lines);
  if (broken && contents.includes("{{")) {
    result.unclassified.push({
      value: "helmfile",
      line: 1,
      reason: "part of the file is a template that Offing does not evaluate",
    });
  }
  const declared = repositories(roots, lines);
  for (const release of roots.flatMap((root) => maps(root.get("releases", true)))) {
    const chart = scalarField(release.get("chart", true), lines);
    const [, alias, name] = /^([^./:][^/:]*)\/([^/]+)$/.exec(chart?.value ?? "") ?? [];
    const repository = alias === undefined ? undefined : declared.get(alias);
    if (!chart || !name || !repository) continue;
    add(result, { value: name, line: chart.line }, scalarField(release.get("version", true), lines), repository);
  }
  return result;
}
