import { readdir, stat } from "node:fs/promises";
import { join, resolve } from "node:path";

import type { SourceUsage, SourceUsageContract } from "../../domain.js";
import { relativePosix } from "../../paths.js";
import type { DetectorUnclassifiedReference } from "../../sdk.js";
import { ignoredDirectories } from "../../source-files.js";
import { analyzePythonFile } from "../../usage/python.js";
import { readOptional } from "../read-optional.js";
import { parseNotebook, type Notebook } from "./parse-notebook.js";
import { addDependency, addExactPin } from "./shared.js";
import type { Declaration, ProjectScan } from "./types.js";

/** Notebooks keep their outputs, images included, so the bound is larger than a source file's. */
export const MAXIMUM_NOTEBOOK_BYTES = 10 * 1024 * 1024;
const MAXIMUM_NOTEBOOKS = 2000;
const MAXIMUM_DEPTH = 16;
const SKIPPED = new Set([
  ...ignoredDirectories,
  ".ipynb_checkpoints",
  "fixtures",
  "__fixtures__",
  "testdata",
  "vendor",
]);

export interface NotebookScan {
  /** The notebook as its own dependency scope; `directory` is the notebook's path. */
  project: ProjectScan;
  code: Notebook["code"];
}

async function notebookFiles(root: string): Promise<string[]> {
  const files: string[] = [];
  async function walk(directory: string, depth: number): Promise<void> {
    if (depth > MAXIMUM_DEPTH || files.length >= MAXIMUM_NOTEBOOKS) return;
    let entries;
    try {
      entries = await readdir(directory, { withFileTypes: true });
    } catch {
      return;
    }
    for (const entry of entries.sort((left, right) => left.name.localeCompare(right.name))) {
      const path = join(directory, entry.name);
      if (entry.isDirectory() && !SKIPPED.has(entry.name)) await walk(path, depth + 1);
      else if (entry.isFile() && /\.ipynb$/i.test(entry.name) && files.length < MAXIMUM_NOTEBOOKS) files.push(path);
    }
  }
  await walk(resolve(root), 0);
  return files;
}

function toScan(path: string, relative: string, notebook: Notebook): NotebookScan {
  const project: ProjectScan = { directory: relative, declarations: [], dependencies: new Map(), resolved: new Map() };
  for (const { name, constraint, source } of notebook.packages) {
    const known = project.dependencies.has(name);
    addDependency(project.dependencies, path, "", name, constraint, source.line);
    const added = project.dependencies.get(name);
    if (!known && added) added.notebook = source.notebook;
    addExactPin(project.resolved, name, constraint);
  }
  for (const { constraint, source } of notebook.condaPython) {
    const exact = /^==\s*(\d+\.\d+(?:\.\d+)?)$/.exec(constraint)?.[1];
    const declaration: Declaration = exact
      ? { path, line: source.line, value: exact, kind: "pinned runtime", notebook: source.notebook }
      : { path, line: source.line, value: constraint, kind: "compatibility range", notebook: source.notebook };
    project.declarations.push(declaration);
  }
  const { kernel } = notebook;
  if (kernel) {
    const { version: value, line, jsonPointer } = kernel;
    project.declarations.push({ path, line, value, kind: "notebook kernel", notebook: { jsonPointer } });
  }
  return { project, code: notebook.code };
}

export async function scanNotebooks(
  root: string,
  unclassified: DetectorUnclassifiedReference[],
): Promise<NotebookScan[]> {
  const scans: NotebookScan[] = [];
  for (const path of await notebookFiles(root)) {
    const relative = relativePosix(root, path);
    const skip = (reason: string): void => {
      unclassified.push({ component: "notebook", reference: relative, reason, location: { path: relative, line: 1 } });
    };
    if ((await stat(path)).size > MAXIMUM_NOTEBOOK_BYTES) {
      skip("the notebook is larger than 10 MiB and was not read");
      continue;
    }
    const contents = await readOptional(path);
    if (contents === undefined) continue;
    const notebook = parseNotebook(contents);
    if (notebook) scans.push(toScan(path, relative, notebook));
    else skip("the file is not readable as an nbformat 4 notebook");
  }
  return scans;
}

/** Usages in notebook cells, at the notebook file's own lines. Cells are parsed together, so imports carry over. */
export async function notebookUsages(
  notebooks: readonly NotebookScan[],
  contracts: readonly SourceUsageContract[],
): Promise<Map<string, SourceUsage[]>> {
  const found = new Map<string, SourceUsage[]>(contracts.map(({ id }) => [id, []]));
  if (contracts.length === 0) return found;
  for (const { project, code } of notebooks) {
    const source = code.map((line) => line.text).join("\n");
    const usages = await analyzePythonFile({ path: project.directory, language: "python", source }, contracts);
    for (const [id, list] of usages ?? []) {
      for (const usage of list) {
        const origin = code[(usage.location.line ?? 1) - 1];
        if (!origin) continue;
        const location = { path: project.directory, line: origin.line, jsonPointer: origin.notebook.jsonPointer };
        found.get(id)?.push({ ...usage, location });
      }
    }
  }
  return found;
}
