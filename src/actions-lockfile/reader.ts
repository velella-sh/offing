import { LineCounter, isMap, isScalar, isSeq, parseDocument } from "yaml";
import type { YAMLMap } from "yaml";

export const lockfilePath = ".github/workflows/actions.lock";
const pin = /^([^/@:\s]+\/[^/@:\s]+)@([^:\s]+)$/;
const commit = /^sha1-([a-f0-9]{40})$/i;
const maxBytes = 2 * 1024 * 1024;

export interface LockEntry {
  commit: string;
  ref: string;
  line: number;
  ownerId: number;
  repoId: number;
  hostname?: string;
  uses: readonly string[];
}

interface ParsedLockfile {
  status: "parsed";
  workflows: ReadonlyMap<string, ReadonlySet<string>>;
  dependencies: ReadonlyMap<string, LockEntry>;
}

export type ActionsLockfile = ParsedLockfile | { status: "missing" | "invalid" | "unsupported" };

export function canonicalPin(value: string): string | undefined {
  const match = pin.exec(value);
  return match?.[1] ? `${match[1].toLowerCase()}@${match[2]}` : undefined;
}

function readPins(node: unknown): Set<string> | undefined {
  if (!isSeq(node)) return undefined;
  const keys = new Set<string>();
  for (const item of node.items) {
    const key = isScalar(item) && typeof item.value === "string" ? canonicalPin(item.value) : undefined;
    if (!key || keys.has(key)) return undefined;
    keys.add(key);
  }
  return keys;
}

function readWorkflows(node: unknown): Map<string, Set<string>> | undefined {
  const workflows = new Map<string, Set<string>>();
  if (node === undefined) return workflows;
  if (!isMap(node)) return undefined;
  for (const { key, value } of node.items) {
    if (!isScalar(key) || typeof key.value !== "string" || !/^\.github\/workflows\/[^/]+\.ya?ml$/i.test(key.value)) {
      return undefined;
    }
    const keys = readPins(value);
    if (!keys) return undefined;
    workflows.set(key.value, keys);
  }
  return workflows;
}

function numericId(value: unknown): number | undefined {
  return typeof value === "number" && Number.isSafeInteger(value) && value > 0 ? value : undefined;
}

function commitLocation(node: unknown, lines: LineCounter): { commit: string; line: number } | undefined {
  if (!isScalar(node) || typeof node.value !== "string" || !node.range) return undefined;
  const sha = commit.exec(node.value)?.[1];
  if (!sha || /^0+$/.test(sha)) return undefined;
  return { commit: sha.toLowerCase(), line: lines.linePos(node.range[0]).line };
}

function validHostname(value: unknown): value is string | undefined {
  return (
    value === undefined ||
    (typeof value === "string" && /^(?:github\.com|[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.ghe\.com)$/.test(value))
  );
}

function readEntry(node: YAMLMap, lines: LineCounter): LockEntry | undefined {
  const ref = node.get("ref");
  const ownerId = numericId(node.get("owner_id"));
  const repoId = numericId(node.get("repo_id"));
  const hostname = node.get("hostname");
  const hash = commitLocation(node.get("commit", true), lines);
  if (!validHostname(hostname) || !hash || typeof ref !== "string" || !ref.trim()) return undefined;
  const uses = node.has("uses") ? readPins(node.get("uses", true)) : new Set<string>();
  if (!uses || ownerId === undefined || repoId === undefined) return undefined;
  return {
    ...hash,
    ref,
    ownerId,
    repoId,
    uses: [...uses].sort(),
    ...(typeof hostname === "string" ? { hostname } : {}),
  };
}

function readDependencies(node: unknown, lines: LineCounter): Map<string, LockEntry> | undefined {
  const dependencies = new Map<string, LockEntry>();
  if (node === undefined) return dependencies;
  if (!isMap(node)) return undefined;
  for (const { key, value } of node.items) {
    const name = isScalar(key) && typeof key.value === "string" ? canonicalPin(key.value) : undefined;
    if (!name || dependencies.has(name) || !isMap(value)) return undefined;
    const entry = readEntry(value, lines);
    if (!entry) return undefined;
    dependencies.set(name, entry);
  }
  return dependencies;
}

export function parseActionsLockfile(contents: string | undefined): ActionsLockfile {
  if (contents === undefined) return { status: "missing" };
  if (Buffer.byteLength(contents) > maxBytes) return { status: "invalid" };
  const lines = new LineCounter();
  const document = parseDocument(contents, { lineCounter: lines, prettyErrors: false });
  if (document.errors.length || !isMap(document.contents)) return { status: "invalid" };
  const root = document.contents;
  if (
    root.items.some(
      ({ key }) => !isScalar(key) || !["version", "workflows", "dependencies"].includes(String(key.value)),
    )
  ) {
    return { status: "invalid" };
  }
  const version = root.get("version");
  if (typeof version !== "string") return { status: "invalid" };
  if (version !== "v0.0.3") return { status: "unsupported" };
  const workflows = readWorkflows(root.get("workflows", true));
  const dependencies = readDependencies(root.get("dependencies", true), lines);
  return workflows && dependencies ? { status: "parsed", workflows, dependencies } : { status: "invalid" };
}
