// Copies the data files @velella/ebb and Offing's source parsers read at run time next to the GitHub Action bundle.
//
// ncc inlines Ebb's code into dist/action/index.js but not the JSON it reads from disk. The Action runs from a
// checkout of this repository with no node_modules, so Ebb finds its registries and the Sigstore trusted root only
// if they sit beside the bundle: dist/action/registry/*.json and dist/action/data/sigstore-trusted-root.json.
//
//   node tools/copy-ebb-data.ts <bundle directory>

import { cp, mkdir, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { basename, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";

const require = createRequire(import.meta.url);

/** The installed @velella/ebb package directory. */
export function ebbPackageDirectory() {
  return dirname(require.resolve("@velella/ebb/package.json"));
}

/** Copies Ebb's run-time data into `destination`, replacing any earlier copy. */
export async function copyEbbData(destination: string, source: string = ebbPackageDirectory()) {
  for (const directory of ["registry", "data"]) {
    await rm(join(destination, directory), { recursive: true, force: true });
  }
  await mkdir(join(destination, "data"), { recursive: true });
  await cp(join(source, "registry"), join(destination, "registry"), {
    recursive: true,
    filter: (path) => basename(path) !== "sources.lock.json",
  });
  await cp(join(source, "data", "sigstore-trusted-root.json"), join(destination, "data", "sigstore-trusted-root.json"));
}

async function copySourceParserAssets(destination: string) {
  const vendor = new URL("../src/usage/vendor/tree-sitter/", import.meta.url);
  const payloads = (await readdir(vendor)).filter((file) => file.endsWith(".wasm.b64"));
  // ncc relocates the runtime into the bundle directory. The parser opens grammar files beside it.
  await Promise.all([
    ...payloads.map((file) => cp(new URL(file, vendor), join(destination, file))),
    cp(new URL("LICENSE", vendor), join(destination, "tree-sitter-LICENSE")),
    cp(new URL("manifest.json", vendor), join(destination, "tree-sitter-manifest.json")),
    cp(new URL("../src/usage/queries/", import.meta.url), join(destination, "queries"), { recursive: true }),
  ]);
}

async function copyReplayWorker(destination: string) {
  // This closure matches replayWorkerModules. The container worker uses only committed Offing code and Node built-ins.
  const modules = [
    "agent-drivers/replay",
    "agent-drivers/contract",
    "agent-drivers/result",
    "autopilot/limits/budget",
    "autopilot/limits/config",
    "autopilot/limits/scope",
    "autopilot/limits/secrets",
  ];
  const directory = join(destination, "replay-worker");
  await rm(directory, { recursive: true, force: true });
  for (const file of modules) {
    const source = await readFile(new URL(`../src/${file}.ts`, import.meta.url), "utf8");
    const compiled = ts.transpileModule(source, {
      compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
    });
    const target = join(directory, file + ".js");
    await mkdir(dirname(target), { recursive: true });
    await writeFile(target, compiled.outputText);
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const destination = process.argv[2];
  if (!destination) {
    console.error("usage: node tools/copy-ebb-data.ts <bundle directory>");
    process.exit(2);
  }
  await copyEbbData(destination);
  await copySourceParserAssets(destination);
  await copyReplayWorker(destination);
}
