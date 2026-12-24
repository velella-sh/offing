// The packages of a monorepo and how they depend on each other, read from declared files only. No build tool runs.
import { basename, join, posix } from "node:path";

import { parse as parseToml } from "smol-toml";

import { parseGoMod } from "./detectors/go/parse-go-mod.js";
import { goWorkUses } from "./detectors/go/parse-go-work.js";
import type { Finding, ScanResult } from "./domain.js";
import { discoverNpmWorkspaces, discoverPythonWorkspaces, findDirectories, readText } from "./workspaces.js";

export type MonorepoTool = "npm" | "turbo" | "nx" | "cargo" | "go" | "uv";

export interface MonorepoPackage {
  /** Unique in the repository: the declared name, or the directory when two packages share one. */
  name: string;
  /** Relative to the root, POSIX; "" is the root itself. */
  directory: string;
  tool: MonorepoTool;
  /** Directories of the workspace packages this one declares a dependency on. */
  dependsOn: string[];
}

/** One manifest before dependency names are resolved inside its own ecosystem. */
interface Declared {
  directory: string;
  tool: MonorepoTool;
  family: "js" | "cargo" | "go" | "python";
  names: string[];
  dependencies: string[];
}

type Table = Record<string, unknown>;

const isTable = (value: unknown): value is Table =>
  typeof value === "object" && value !== null && !Array.isArray(value);
const table = (value: unknown): Table => (isTable(value) ? value : {});
const strings = (value: unknown): string[] =>
  Array.isArray(value) ? value.filter((item): item is string => typeof item === "string" && item !== "") : [];

async function document(path: string, parse: (text: string) => unknown): Promise<Table> {
  const text = await readText(path);
  if (text === undefined) return {};
  try {
    return table(parse(text));
  } catch {
    // A manifest that does not parse declares nothing.
    return {};
  }
}
const json = (path: string): Promise<Table> => document(path, (text) => JSON.parse(text));
const toml = (path: string): Promise<Table> => document(path, parseToml);

/** `./a/b/` as `a/b`, `.` as the root; undefined when it leaves the repository. */
function relativeDirectory(path: string): string | undefined {
  const normal = posix.normalize(path).replace(/\/+$/, "");
  if (normal === ".") return "";
  return normal.startsWith("..") || posix.isAbsolute(normal) ? undefined : normal;
}

const NPM_DEPENDENCY_KEYS = ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"];

async function javaScriptPackages(root: string): Promise<Declared[]> {
  const nx = (await readText(join(root, "nx.json"))) !== undefined;
  const turbo = (await readText(join(root, "turbo.json"))) !== undefined;
  const tool: MonorepoTool = nx ? "nx" : turbo ? "turbo" : "npm";
  const projects = nx ? await findDirectories(root, ["project.json"], ["**"], []) : [];
  const directories = [...new Set([...(await discoverNpmWorkspaces(root)), ...projects])];
  return Promise.all(
    directories.map(async (directory) => {
      const manifest = await json(join(root, directory, "package.json"));
      const project = nx ? await json(join(root, directory, "project.json")) : {};
      const names = strings([project.name, manifest.name]);
      return {
        directory,
        tool,
        family: "js" as const,
        names: names.length > 0 ? names : [basename(directory)],
        dependencies: [
          ...NPM_DEPENDENCY_KEYS.flatMap((key) => Object.keys(table(manifest[key]))),
          ...strings(project.implicitDependencies),
        ],
      };
    }),
  );
}

/** The crate names a Cargo manifest depends on, following `package =` renames and workspace inheritance. */
function cargoDependencies(manifest: Table, shared: Table): string[] {
  const sections = [manifest, ...Object.values(table(manifest.target)).map(table)];
  return sections.flatMap((section) =>
    ["dependencies", "dev-dependencies", "build-dependencies"].flatMap((key) =>
      Object.entries(table(section[key])).map(([alias, value]) => {
        const spec = table(value).workspace === true ? table(shared[alias]) : table(value);
        return typeof spec.package === "string" ? spec.package : alias;
      }),
    ),
  );
}

async function cargoPackages(root: string): Promise<Declared[]> {
  const workspace = table((await toml(join(root, "Cargo.toml"))).workspace);
  if (Object.keys(workspace).length === 0) return [];
  // shortcut: path dependencies Cargo adds as members on its own are not read, add them if a workspace omits `members`.
  const members = await findDirectories(root, ["Cargo.toml"], strings(workspace.members), strings(workspace.exclude));
  const shared = table(workspace.dependencies);
  const found = await Promise.all(
    ["", ...members].map(async (directory): Promise<Declared[]> => {
      const manifest = await toml(join(root, directory, "Cargo.toml"));
      const names = strings([table(manifest.package).name]);
      if (names.length === 0) return [];
      return [{ directory, tool: "cargo", family: "cargo", names, dependencies: cargoDependencies(manifest, shared) }];
    }),
  );
  return found.flat();
}

async function goPackages(root: string): Promise<Declared[]> {
  const uses = goWorkUses((await readText(join(root, "go.work"))) ?? "");
  const directories = [...new Set(uses.map(relativeDirectory))].filter((directory) => directory !== undefined);
  const found = await Promise.all(
    directories.map(async (directory): Promise<Declared[]> => {
      const contents = await readText(join(root, directory, "go.mod"));
      if (contents === undefined) return [];
      const name = /^module\s+"?([^\s"]+)/m.exec(contents)?.[1] ?? directory;
      const dependencies = parseGoMod(contents).flatMap((entry) => (entry.kind === "require" ? [entry.module] : []));
      return [{ directory, tool: "go", family: "go", names: [name], dependencies }];
    }),
  );
  return found.flat();
}

/** PEP 503 name comparison. */
const pythonName = (name: string): string => name.toLowerCase().replace(/[-_.]+/g, "-");

async function pythonPackages(root: string): Promise<Declared[]> {
  const members = await discoverPythonWorkspaces(root);
  return Promise.all(
    members.map(async (directory) => {
      const project = table((await toml(join(root, directory, "pyproject.toml"))).project);
      const [name = basename(directory)] = strings([project.name]);
      return {
        directory,
        tool: "uv" as const,
        family: "python" as const,
        names: [pythonName(name)],
        dependencies: strings(project.dependencies).map((line) =>
          pythonName(/^\s*([A-Za-z0-9._-]+)/.exec(line)?.[1] ?? ""),
        ),
      };
    }),
  );
}

/** Resolves dependency names to directories and merges manifests that share a directory. */
function resolvePackages(declared: readonly Declared[]): MonorepoPackage[] {
  const directoryOf = new Map(
    declared.flatMap((entry) => entry.names.map((name) => [`${entry.family}:${name}`, entry.directory] as const)),
  );
  const packages = new Map<string, MonorepoPackage>();
  for (const { directory, tool, family, names, dependencies } of declared) {
    const merged = packages.get(directory) ?? { name: names[0] ?? directory, directory, tool, dependsOn: [] };
    const targets = dependencies.flatMap((name) => directoryOf.get(`${family}:${name}`) ?? []);
    merged.dependsOn = [...new Set([...merged.dependsOn, ...targets])].filter((target) => target !== directory).sort();
    packages.set(directory, merged);
  }
  const all = [...packages.values()].sort((left, right) => left.directory.localeCompare(right.directory));
  const names = all.map((entry) => entry.name);
  return all.map((entry) =>
    names.indexOf(entry.name) === names.lastIndexOf(entry.name) ? entry : { ...entry, name: entry.directory || "." },
  );
}

/** Every workspace package of the repository at `root`; empty when it declares no workspace. */
export async function discoverPackages(root: string): Promise<MonorepoPackage[]> {
  const found = await Promise.all([
    javaScriptPackages(root),
    cargoPackages(root),
    goPackages(root),
    pythonPackages(root),
  ]);
  return resolvePackages(found.flat());
}

/** The deepest package directory holding `path`. */
function ownerOf(packages: readonly MonorepoPackage[], path: string): MonorepoPackage | undefined {
  let best: MonorepoPackage | undefined;
  for (const entry of packages) {
    const holds = entry.directory === "" || path === entry.directory || path.startsWith(`${entry.directory}/`);
    if (holds && (!best || entry.directory.length > best.directory.length)) best = entry;
  }
  return best;
}

/** The owners and every package that depends on one of them, directly or not. */
function affectedDirectories(packages: readonly MonorepoPackage[], owners: readonly string[]): Set<string> {
  const affected = new Set(owners);
  // A Set visits entries added during iteration, so this walks the whole reverse graph and ends on cycles.
  for (const directory of affected) {
    for (const entry of packages) if (entry.dependsOn.includes(directory)) affected.add(entry.directory);
  }
  return affected;
}

/** Each finding with the packages it sits in and how many packages that reaches. */
export function annotatePackages(result: ScanResult, packages: readonly MonorepoPackage[]): ScanResult {
  if (packages.length === 0) return result;
  const findings = result.findings.map((finding) => {
    const paths = [finding.location, ...(finding.usages ?? []).map((usage) => usage.location)];
    const owners = [...new Set(paths.flatMap(({ path }) => ownerOf(packages, path) ?? []))];
    return {
      ...finding,
      ...(owners.length > 0 ? { packages: owners.map((owner) => owner.name).sort() } : {}),
      affectedPackages: affectedDirectories(
        packages,
        owners.map((owner) => owner.directory),
      ).size,
    };
  });
  return { ...result, findings };
}

export async function withPackages(result: ScanResult): Promise<ScanResult> {
  return annotatePackages(result, await discoverPackages(result.root));
}

/** `--package`: the findings of one package, named by its name or directory; a message when there is no such one. */
export async function selectPackage(result: ScanResult, wanted: string): Promise<ScanResult | string> {
  const packages = await discoverPackages(result.root);
  const directory = relativeDirectory(wanted);
  const match =
    packages.find((entry) => entry.name === wanted) ?? packages.find((entry) => entry.directory === directory);
  if (!match) {
    const known = packages.map((entry) => entry.name).join(", ");
    return known
      ? `Unknown package: ${wanted}. Packages: ${known}.`
      : "--package needs a repository that declares workspace packages.";
  }
  const findings = annotatePackages(result, packages).findings.filter((finding) =>
    finding.packages?.includes(match.name),
  );
  return { ...result, findings };
}

/** Findings grouped by package, most findings first. Empty outside a monorepo. */
export function packageGroups(findings: readonly Finding[]): { name: string; findings: Finding[] }[] {
  const groups = new Map<string, Finding[]>();
  for (const finding of findings) {
    for (const name of finding.packages ?? []) groups.set(name, [...(groups.get(name) ?? []), finding]);
  }
  return [...groups]
    .map(([name, grouped]) => ({ name, findings: grouped }))
    .sort((left, right) => right.findings.length - left.findings.length || left.name.localeCompare(right.name));
}
