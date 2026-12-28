import { readFile, realpath, stat } from "node:fs/promises";
import { isAbsolute, relative, resolve, sep } from "node:path";

import { relativePosix } from "../paths.js";
import { DETECTOR_LIMITS, type DetectorFinding, type DetectorUnclassifiedReference } from "../sdk.js";

/** GitHub stops nested composite actions and reusable workflows at this depth. */
const MAX_DEPTH = 10;
/** `./` is relative to the workspace, `$/` to the repository at the running ref; both name a file of this repository. */
const LOCAL_USES = /^\s*(?:-\s*)?uses\s*:\s*["']?([.$]\/[^\s#"']*)["']?(?:\s+#.*)?\s*$/;

export interface LocalFile {
  /** Relative to the scanned root, with forward slashes. */
  path: string;
  contents: string;
}

export interface LocalReferences {
  /** The local actions the workflows reach. */
  actions: LocalFile[];
  /** For each file reached through a local reference: the calling workflow, then each reference on the way. */
  chains: Map<string, string[]>;
  unclassified: DetectorUnclassifiedReference[];
}

interface Node extends LocalFile {
  chain: string[];
  /** The files above this one, to tell a cycle from a second use. */
  above: string[];
}

function localUses(contents: string): { target: string; line: number }[] {
  return contents.split(/\r?\n/).flatMap((text, index) => {
    const target = LOCAL_USES.exec(text)?.[1];
    return target ? [{ target, line: index + 1 }] : [];
  });
}

function outside(root: string, path: string): boolean {
  const inner = relative(root, path);
  return inner === ".." || inner.startsWith(`..${sep}`) || isAbsolute(inner);
}

/** The `action.yml` of a local action folder, or why it is not read. Never leaves the repository. */
async function readAction(root: string, folder: string): Promise<LocalFile | string> {
  const directory = resolve(root, folder);
  if (outside(root, directory)) return "the path leaves the repository";
  for (const name of ["action.yml", "action.yaml"]) {
    const file = resolve(directory, name);
    try {
      // A symbolic link must not lead out either.
      const real = await realpath(file);
      if (outside(await realpath(root), real)) return "the path leaves the repository";
      const info = await stat(real);
      if (!info.isFile()) continue;
      if (info.size > DETECTOR_LIMITS.maximumFileBytes) return "action.yml is too large to read";
      return {
        path: relativePosix(root, file),
        contents: await readFile(real, "utf8"),
      };
    } catch (error) {
      const code = error instanceof Error && "code" in error ? error.code : undefined;
      if (code !== "ENOENT" && code !== "ENOTDIR") throw error;
    }
  }
  return "no action.yml is at this path in the repository";
}

/** Why a reference is not followed, or the file it names. */
async function target(
  root: string,
  workflows: ReadonlyMap<string, LocalFile>,
  name: string,
): Promise<LocalFile | string> {
  if (!/\.ya?ml$/i.test(name)) return readAction(root, name);
  return workflows.get(name) ?? "no workflow file is at this path";
}

interface Walk {
  root: string;
  workflows: ReadonlyMap<string, LocalFile>;
  seen: Set<string>;
  result: LocalReferences;
}

async function walk({ root, workflows, seen, result }: Walk, starts: readonly LocalFile[]): Promise<void> {
  const queue: Node[] = starts.map((file) => ({ ...file, chain: [file.path], above: [] }));
  for (const file of starts) seen.add(file.path);
  for (const node of queue) {
    for (const { target: reference, line } of localUses(node.contents)) {
      const next = await target(root, workflows, reference.slice(2));
      const above = [...node.above, node.path];
      const reason = typeof next === "string" ? next : refusal(node, above, next.path, seen);
      if (reason !== undefined) {
        result.unclassified.push({
          component: reference,
          reference,
          reason: node.chain.length > 1 ? `${reason} (used through ${node.chain.join(" > ")})` : reason,
          location: { path: node.path, line },
        });
      }
      if (typeof next === "string" || reason !== undefined || seen.has(next.path)) continue;
      seen.add(next.path);
      const chain = [...node.chain, reference];
      result.chains.set(next.path, chain);
      if (!workflows.has(next.path)) result.actions.push(next);
      queue.push({ ...next, chain, above });
    }
  }
}

/** Why a file that exists is still not followed. */
function refusal(node: Node, above: readonly string[], next: string, seen: ReadonlySet<string>): string | undefined {
  if (above.includes(next)) return "the reference is part of a cycle";
  if (!seen.has(next) && node.chain.length > MAX_DEPTH)
    return `local references are nested more than ${MAX_DEPTH} deep`;
  return undefined;
}

/** Follows every `./` and `$/` reference of the workflows, breadth first, so each chain is the shortest one. */
export async function followLocalReferences(root: string, files: readonly string[]) {
  const workflows = await Promise.all(
    files.map(async (file) => ({ path: relativePosix(root, file), contents: await readFile(file, "utf8") })),
  );
  const called = new Set(workflows.flatMap(({ contents }) => localUses(contents).map(({ target }) => target.slice(2))));
  const state: Walk = {
    root,
    workflows: new Map(workflows.map((file) => [file.path, file])),
    seen: new Set(),
    result: { actions: [], chains: new Map(), unclassified: [] },
  };
  // Start at the workflows nothing calls, so a chain begins at the real caller.
  await walk(
    state,
    workflows.filter(({ path }) => !called.has(path)),
  );
  for (const file of workflows) if (!state.seen.has(file.path)) await walk(state, [file]);
  /** The workflows and the local actions they reach. */
  return { ...state.result, files: [...workflows, ...state.result.actions] };
}

/** Adds to each finding the chain that reaches its file. */
export function withLocalPaths(
  findings: readonly DetectorFinding[],
  chains: LocalReferences["chains"],
): DetectorFinding[] {
  return findings.map((finding) => {
    const chain = chains.get(finding.location.path);
    return chain ? { ...finding, dependencyPath: chain } : finding;
  });
}
