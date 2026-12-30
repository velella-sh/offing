import { lstat, readFile } from "node:fs/promises";
import { join, posix } from "node:path";

import { declarationLine, parsePackageManifest } from "../../detectors/npm/manifest.js";
import { collectPyprojectRuntime } from "../../detectors/python/parse-pyproject.js";
import { parseTomlDocument } from "../../detectors/python/shared.js";
import { DETECTOR_LIMITS } from "../../sdk.js";
import { discoverNpmWorkspaces, discoverPythonWorkspaces } from "../../workspaces.js";
import type { WorkflowSnapshot } from "../actions.js";
import { runtimeRef, workflowRuntimeOccurrences } from "../runtimes.js";
import type { UpgradeOccurrence } from "../scope.js";

type Ecosystem = "node" | "python";

async function fileText(root: string, path: string): Promise<string | undefined> {
  const full = join(root, path);
  const info = await lstat(full).catch((error: NodeJS.ErrnoException) => {
    if (error.code !== "ENOENT") throw error;
    return undefined;
  });
  return info?.isFile() && info.size <= DETECTOR_LIMITS.maximumFileBytes ? readFile(full, "utf8") : undefined;
}

interface Declaration {
  key: string;
  line: number;
  value: string;
}

function nodeDeclarations(contents: string): Declaration[] {
  let manifest: ReturnType<typeof parsePackageManifest>;
  try {
    manifest = parsePackageManifest(contents);
  } catch (error) {
    if (error instanceof SyntaxError) return [];
    throw error;
  }
  return (["engines", "volta"] as const).flatMap((key) => {
    const value = manifest[key]?.node;
    return typeof value === "string" ? [{ key, value, line: declarationLine(contents, key, "node") }] : [];
  });
}

function pythonDeclarations(path: string, contents: string): Declaration[] {
  const document = parseTomlDocument(contents);
  if (!document) return [];
  return collectPyprojectRuntime(path, contents, document)
    .filter(({ kind }) => kind === "compatibility range")
    .map(({ value, line }) => ({
      key: /^\s*python\s*=/.test(contents.split(/\r?\n/)[line - 1] ?? "") ? "poetry" : "requires-python",
      line,
      value,
    }));
}

function pinDeclaration(contents: string): Declaration[] {
  const lines = contents.split(/\r?\n/);
  const index = lines.findIndex((line) => line.trim() && !line.trimStart().startsWith("#"));
  const value = lines[index]?.trim();
  return value ? [{ key: "version", line: index + 1, value }] : [];
}

function declarations(path: string, contents: string): Declaration[] {
  switch (posix.basename(path)) {
    case "package.json":
      return nodeDeclarations(contents);
    case "pyproject.toml":
      return pythonDeclarations(path, contents);
    default:
      return pinDeclaration(contents);
  }
}

async function manifests(
  root: string,
  directories: readonly string[],
  runtime: Ecosystem,
): Promise<UpgradeOccurrence[]> {
  const filenames =
    runtime === "node" ? ["package.json", ".nvmrc", ".node-version"] : ["pyproject.toml", ".python-version"];
  const scopes = await Promise.all(
    [".", ...directories].map(async (workspace) => {
      const files = await Promise.all(
        filenames.map(async (filename) => {
          const path = posix.join(workspace, filename);
          const contents = await fileText(root, path);
          if (contents === undefined) return [];
          return declarations(path, contents).map(
            ({ key, line, value }): UpgradeOccurrence => ({
              ecosystem: runtime,
              identity: runtime,
              workspace,
              slot: JSON.stringify([path, key]),
              source: "manifest",
              location: { path, line },
              ...runtimeRef(value),
            }),
          );
        }),
      );
      return files.flat();
    }),
  );
  return scopes.flat();
}

export async function runtimeOccurrences(root: string, workflows: readonly WorkflowSnapshot[]) {
  // Workspace discovery reads its own configuration. Reject symlinked root configs before using that reader.
  const nodeConfig = await realConfigs(root, ["package.json", "pnpm-workspace.yaml", "lerna.json"]);
  const pythonConfig = await realConfigs(root, ["pyproject.toml"]);
  const [node, python] = await Promise.all([
    nodeConfig ? discoverNpmWorkspaces(root) : [],
    pythonConfig ? discoverPythonWorkspaces(root) : [],
  ]);
  return [
    ...(await manifests(root, node, "node")),
    ...(await manifests(root, python, "python")),
    ...workflows.flatMap((file) => [
      ...workflowRuntimeOccurrences(file, "node"),
      ...workflowRuntimeOccurrences(file, "python"),
    ]),
  ];
}

async function realConfigs(root: string, files: readonly string[]): Promise<boolean> {
  for (const file of files) {
    const info = await lstat(join(root, file)).catch((error: NodeJS.ErrnoException) => {
      if (error.code !== "ENOENT") throw error;
      return undefined;
    });
    if (info?.isSymbolicLink()) return false;
  }
  return true;
}
