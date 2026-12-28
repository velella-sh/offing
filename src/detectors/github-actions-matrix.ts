import { isAlias, isMap, isNode, isScalar, isSeq } from "yaml";
import type { Document, LineCounter, Node, Scalar, YAMLMap } from "yaml";

/**
 * Expands `strategy.matrix` by GitHub's rules and resolves `matrix.*` and constant `env.*` expressions. Nothing is
 * evaluated: an expression Offing cannot resolve keeps its text, so the caller reports it as unclassified.
 */

/** GitHub runs at most this many jobs from one matrix. */
export const MATRIX_LIMIT = 256;

type Combination = Map<string, Node>;

export interface Matrix {
  combinations: Combination[];
  /** Part of the matrix is built at run time or is over the limit, so more combinations may exist. */
  dynamic: boolean;
}

export interface InputScope {
  document: Document;
  lines: LineCounter;
  matrix?: Matrix | undefined;
  /** `env` blocks from the nearest (step) to the farthest (workflow). */
  env: readonly unknown[];
}

export interface ResolvedInput {
  value: string;
  /** The line the value is written on: in the matrix or `env` block when it comes from one. */
  line: number;
  expression: boolean;
  /** The matrix combinations that give this value. */
  combinations?: string[];
}

const REFERENCE = /\$\{\{\s*(matrix|env)((?:\.[A-Za-z0-9_-]+)+)\s*\}\}/g;

/** The text a scalar was written as: YAML reads `16.10` as the number 16.1, so numbers use their source. */
export function runtimeInputText(node: Node): string | undefined {
  if (!isScalar(node)) return undefined;
  if (typeof node.value === "string") return node.value.trim();
  if (typeof node.value === "number") return (node.source ?? String(node.value)).trim();
  return undefined;
}

function follow(document: Document, node: unknown): Node | undefined {
  const target = isAlias(node) ? node.resolve(document) : node;
  return isNode(target) ? target : undefined;
}

function child(document: Document, node: unknown, key: string): Node | undefined {
  return isMap(node) ? follow(document, node.get(key, true)) : undefined;
}

/** Whether every part of `rule` is in `value`: `exclude` and `include` match objects partially. */
function contains(value: unknown, rule: unknown): boolean {
  if (rule === null || typeof rule !== "object") return Object.is(value, rule);
  if (value === null || typeof value !== "object") return false;
  const parts = new Map(Object.entries(value));
  return Object.entries(rule).every(([key, part]) => contains(parts.get(key), part));
}

function matches(document: Document, value: Node | undefined, rule: Node): boolean {
  return value !== undefined && contains(value.toJS(document), rule.toJS(document));
}

function keyText(key: unknown): string {
  return String(isScalar(key) ? key.value : key);
}

function vectorsOf(document: Document, matrix: YAMLMap): Array<[string, Node[]]> {
  return matrix.items.flatMap((pair): Array<[string, Node[]]> => {
    const key = keyText(pair.key);
    const value = follow(document, pair.value);
    if (key === "include" || key === "exclude" || !value) return [];
    // A list built at run time stays one opaque value, which never resolves.
    const values = isSeq(value) ? value.items.flatMap((item) => follow(document, item) ?? []) : [value];
    return [[key, values]];
  });
}

/** The `include` or `exclude` entries, and whether any of them could not be read. */
function entriesOf(document: Document, node: Node | undefined): { entries: Combination[]; dynamic: boolean } {
  if (node === undefined) return { entries: [], dynamic: false };
  if (!isSeq(node)) return { entries: [], dynamic: true };
  const items = node.items.map((item) => follow(document, item));
  const maps = items.filter((item): item is YAMLMap => isMap(item));
  const entries = maps.map(
    (map) =>
      new Map(
        map.items.flatMap((pair): Array<[string, Node]> => {
          const value = follow(document, pair.value);
          return value ? [[keyText(pair.key), value]] : [];
        }),
      ),
  );
  return { entries, dynamic: maps.length < items.length };
}

/** Extends the original combinations it does not overwrite, or else adds its own. */
function applyInclude(
  document: Document,
  combinations: Combination[],
  entries: readonly Combination[],
  vectorKeys: ReadonlySet<string>,
): void {
  const original = [...combinations];
  for (const entry of entries) {
    const targets = original.filter((combination) =>
      [...entry].every(([key, node]) => !vectorKeys.has(key) || matches(document, combination.get(key), node)),
    );
    if (targets.length === 0) combinations.push(new Map(entry));
    for (const target of targets) {
      for (const [key, node] of entry) if (!vectorKeys.has(key)) target.set(key, node);
    }
  }
}

/** The jobs of a workflow, or the `runs` of a composite action, which holds `steps` as a job does. */
export function jobEntries(root: YAMLMap): readonly { key: unknown; value: unknown }[] {
  const jobs = root.get("jobs", true);
  if (isMap(jobs)) return jobs.items;
  const runs = root.get("runs", true);
  return isMap(runs) && runs.get("using") === "composite" ? [{ key: undefined, value: runs }] : [];
}

/** The job's matrix as the combinations GitHub would run, or undefined when the job has none. */
export function expandMatrix(document: Document, job: YAMLMap): Matrix | undefined {
  const matrix = child(document, child(document, job, "strategy"), "matrix");
  if (matrix === undefined) return undefined;
  if (!isMap(matrix)) return { combinations: [], dynamic: true };
  const vectors = vectorsOf(document, matrix);
  const size = vectors.reduce((total, [, values]) => total * values.length, 1);
  if (size > MATRIX_LIMIT) return { combinations: [], dynamic: true };
  let combinations: Combination[] = vectors.length > 0 ? [new Map<string, Node>()] : [];
  for (const [key, values] of vectors) {
    combinations = combinations.flatMap((combination) => values.map((value) => new Map(combination).set(key, value)));
  }
  const exclude = entriesOf(document, child(document, matrix, "exclude"));
  combinations = combinations.filter(
    (combination) =>
      !exclude.entries.some((rule) => [...rule].every(([key, node]) => matches(document, combination.get(key), node))),
  );
  const include = entriesOf(document, child(document, matrix, "include"));
  applyInclude(document, combinations, include.entries, new Set(vectors.map(([key]) => key)));
  return {
    combinations: combinations.slice(0, MATRIX_LIMIT),
    dynamic: include.dynamic || exclude.dynamic || combinations.length > MATRIX_LIMIT,
  };
}

interface Substitution {
  text: string;
  /** The first matrix or `env` value put into the text. */
  source?: Node;
  /** A referenced matrix key has no value in this combination. */
  missing: boolean;
}

function lookup(scope: InputScope, context: string, path: string[], combination?: Combination): Node | undefined {
  const [head = "", ...rest] = path;
  const start =
    context === "matrix"
      ? combination?.get(head)
      : scope.env.map((env) => child(scope.document, env, head)).find((node) => node !== undefined);
  return rest.reduce<Node | undefined>((node, key) => child(scope.document, node, key), start);
}

function substitute(scope: InputScope, raw: string, combination?: Combination, inEnv = false): Substitution {
  let source: Node | undefined;
  let missing = false;
  const text = raw.replace(REFERENCE, (expression: string, context: string, path: string) => {
    if (context === "env" && inEnv) return expression;
    const node = lookup(scope, context, path.slice(1).split("."), combination);
    if (node === undefined) {
      missing ||= context === "matrix";
      return expression;
    }
    let value = isScalar(node) ? (runtimeInputText(node) ?? String(node.value)) : undefined;
    let from = node;
    if (value !== undefined && context === "env") {
      // An `env` value may itself name the matrix.
      const inner = substitute(scope, value, combination, true);
      missing ||= inner.missing;
      value = inner.text;
      from = inner.source ?? node;
    }
    if (value === undefined) return expression;
    source ??= from;
    return value;
  });
  return { text, missing, ...(source ? { source } : {}) };
}

function usesMatrix(scope: InputScope, raw: string): boolean {
  return [...raw.matchAll(REFERENCE)].some(([, context, path = ""]) => {
    if (context === "matrix") return true;
    const node = lookup(scope, "env", path.slice(1).split("."));
    return isScalar(node) && /\$\{\{\s*matrix\./.test(String(node.value));
  });
}

function label(document: Document, combination: Combination): string {
  return [...combination]
    .map(([key, node]) => {
      const value = isScalar(node) ? runtimeInputText(node) : undefined;
      return `${key}=${value ?? JSON.stringify(node.toJS(document))}`;
    })
    .join(", ");
}

/** The value one combination gives, or undefined when the combination has none. */
function resolveOne(
  scope: InputScope,
  node: Scalar,
  raw: string,
  combination: Combination | undefined,
): ResolvedInput | undefined {
  const lineOf = (target: Node): number => scope.lines.linePos(target.range?.[0] ?? 0).line;
  const found = substitute(scope, raw, combination);
  // GitHub gives an empty value where a combination lacks the key, so that job declares nothing here.
  if (found.missing && combination) return undefined;
  const expression = found.text.includes("${{");
  // A block scalar keeps its own line: its rows are counted from the header.
  const line = expression || raw.includes("\n") || !found.source ? lineOf(node) : lineOf(found.source);
  return { value: expression ? raw : found.text, line, expression };
}

/** Every value one input takes across the job's combinations. */
export function resolveInput(scope: InputScope, node: Scalar): ResolvedInput[] {
  const raw = runtimeInputText(node);
  if (!raw) return [];
  const unresolved = {
    value: raw,
    line: scope.lines.linePos(node.range?.[0] ?? 0).line,
  };
  if (!raw.includes("${{")) return [{ ...unresolved, expression: false }];
  const matrix = usesMatrix(scope, raw) ? scope.matrix : undefined;
  const results = new Map<string, ResolvedInput>();
  let resolved = 0;
  for (const combination of matrix ? matrix.combinations : [undefined]) {
    const found = resolveOne(scope, node, raw, combination);
    if (!found) continue;
    resolved += 1;
    const key = JSON.stringify([found.value, found.line]);
    const entry = results.get(key) ?? found;
    if (combination) (entry.combinations ??= []).push(label(scope.document, combination));
    results.set(key, entry);
  }
  // A matrix built at run time, or one that never defines the key, leaves the expression unresolved.
  const unknown = matrix !== undefined && (matrix.dynamic || resolved === 0);
  const extra = unknown ? [{ ...unresolved, expression: true }] : [];
  return [...results.values(), ...extra].filter((entry) => entry.value !== "");
}

/** ` (matrix: node=16, os=ubuntu-latest)` for a summary or reason, or nothing outside a matrix. */
export function matrixNote(combinations: readonly string[] | undefined): string {
  if (!combinations?.length) return "";
  const shown = combinations.slice(0, 3).join("; ");
  const more = combinations.length > 3 ? `; and ${combinations.length - 3} more` : "";
  return ` (matrix: ${shown}${more})`;
}
