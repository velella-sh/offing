// The exact versions a repository states, one fact per statement. Nothing is resolved over the network or guessed:
// a range, a variable, or a lockfile with two versions of one package yields no fact.

import { dirname, posix, resolve } from "node:path";

import { bundledCompatibilityTables } from "@velella/ebb/compat";

import { parseAndroidLibsVersionsToml } from "../detectors/android/parse-libs-versions-toml.js";
import { parseAndroidSettingsGradle } from "../detectors/android/parse-settings-gradle.js";
import { parseCompose } from "../detectors/container/parse-compose.js";
import { parseImageReference } from "../detectors/container/parse-image.js";
import { parseGradle } from "../detectors/java/parse-gradle.js";
import { parsePom } from "../detectors/java/parse-pom.js";
import { parseWrapper } from "../detectors/java/parse-wrapper.js";
import { collectLockData } from "../detectors/npm/lockfiles/index.js";
import { collectLockfiles } from "../detectors/python/parse-lockfiles.js";
import { collectPyprojectDependencies } from "../detectors/python/parse-pyproject.js";
import { parseRequirement, parseTomlDocument } from "../detectors/python/shared.js";
import type { DirectDependency, ResolvedVersions } from "../detectors/python/types.js";
import type { Incompatibility, IncompatibilityDomain, SourceLocation } from "../domain.js";
import { javaCollector } from "../drift/java.js";
import { nodejsDriftCollector } from "../drift/nodejs.js";
import { pythonCollector } from "../drift/python.js";
import { listRepositoryFiles } from "../engine/discover.js";
import { nodeFileSystem } from "../node-file-system.js";
import { readBoundedFile } from "../package-files.js";

export interface VersionFact {
  readonly purl: string;
  readonly version: string;
  readonly location: SourceLocation;
  /** Repository-relative directory the statement belongs to; `.` is the repository root. */
  readonly workspace: string;
  /** True when `version` names a release line (`20`, `3.11`), so only a verdict every patch shares counts. */
  readonly line?: boolean;
  /** The official build a wheel was made for, such as `cu121`. */
  readonly build?: string;
}

export interface RepositoryFile {
  readonly path: string;
  readonly workspace: string;
  readonly contents: string;
}

export interface Repository {
  readonly root: string;
  readonly paths: readonly string[];
  /** The files whose base name passes `wanted`, skipping unreadable and oversized ones. */
  read(wanted: (name: string, path: string) => boolean): Promise<RepositoryFile[]>;
}

export async function openRepository(root: string, ignored: (path: string) => boolean): Promise<Repository> {
  const paths = (await listRepositoryFiles(root, nodeFileSystem)).filter((path) => !ignored(path));
  return {
    root,
    paths,
    async read(wanted) {
      const files: RepositoryFile[] = [];
      for (const path of paths.filter((candidate) => wanted(posix.basename(candidate), candidate))) {
        const contents = (await readBoundedFile(resolve(root, path)).catch(() => undefined))?.contents;
        if (contents !== undefined) files.push({ path, workspace: dirname(path), contents });
      }
      return files;
    },
  };
}

/** The PURLs any Ebb compatibility table names, as a subject or as a requirement. */
export function tablePurls(): ReadonlySet<string> {
  const rows = bundledCompatibilityTables().flatMap((table) => table.rows);
  return new Set(rows.flatMap((row) => [row.subject, ...row.requires.map((requirement) => requirement.purl)]));
}

export function lineOf(contents: string, needle: string): number {
  const index = contents.indexOf(needle);
  return index === -1 ? 1 : contents.slice(0, index).split("\n").length;
}

export function fact(
  file: RepositoryFile,
  purl: string,
  version: string,
  line: number,
  extra: { line?: boolean; build?: string; workspace?: string } = {},
): VersionFact {
  return {
    purl,
    version,
    location: { path: file.path, line },
    workspace: file.workspace,
    ...extra,
  };
}

function json(contents: string): Record<string, unknown> {
  try {
    const value: unknown = JSON.parse(contents);
    return typeof value === "object" && value !== null ? { ...value } : {};
  } catch {
    return {};
  }
}

function record(value: unknown): Record<string, unknown> {
  return typeof value === "object" && value !== null ? { ...value } : {};
}

/** The only version the nearest lockfile resolves `name` to, or nothing when it has none or several. */
async function lockedVersion(
  root: string,
  workspace: string,
  name: string,
  load: (directory: string) => Promise<ResolvedVersions>,
): Promise<string | undefined> {
  for (let directory = workspace; ; directory = dirname(directory)) {
    const versions = (await load(resolve(root, directory))).get(name);
    if (versions) return versions.size === 1 ? [...versions][0] : undefined;
    if (directory === ".") return undefined;
  }
}

function cached<T>(load: (directory: string) => Promise<T>): (directory: string) => Promise<T> {
  const seen = new Map<string, Promise<T>>();
  return (directory) => {
    const found = seen.get(directory) ?? load(directory);
    seen.set(directory, found);
    return found;
  };
}

const EXACT_NPM = /^v?(\d+\.\d+\.\d+(?:-[\w.]+)?)$/;

async function npmFacts(repository: Repository, known: ReadonlySet<string>): Promise<VersionFact[]> {
  const locks = cached(async (directory) => (await collectLockData(directory)).versions);
  const facts: VersionFact[] = [];
  for (const file of await repository.read((name) => name === "package.json")) {
    const manifest = json(file.contents);
    const declared = {
      ...record(manifest.devDependencies),
      ...record(manifest.dependencies),
    };
    for (const [name, spec] of Object.entries(declared)) {
      const purl = `pkg:npm/${name.replace(/^@/, "%40")}`;
      if (!known.has(purl) || typeof spec !== "string") continue;
      const version = EXACT_NPM.exec(spec)?.[1] ?? (await lockedVersion(repository.root, file.workspace, name, locks));
      if (version !== undefined) facts.push(fact(file, purl, version, lineOf(file.contents, `"${name}"`)));
    }
  }
  return facts;
}

function pythonDependencies(file: RepositoryFile): { name: string; constraint: string; line: number }[] {
  if (file.path.endsWith("pyproject.toml")) {
    const document = parseTomlDocument(file.contents);
    const found = new Map<string, DirectDependency>();
    if (document) collectPyprojectDependencies(file.path, file.contents, document, found, new Map());
    return [...found.values()];
  }
  return file.contents.split(/\r?\n/).flatMap((text, index) => {
    const requirement = parseRequirement(text.replace(/\s#.*$/, ""));
    return requirement ? [{ ...requirement, line: index + 1 }] : [];
  });
}

const EXACT_PYTHON = /^\s*={2,3}\s*(\d+(?:\.\d+)*(?:(?:a|b|rc|\.post)\d+)?)(?:\+(\w+))?\s*(?:;.*)?$/;

async function pythonFacts(repository: Repository, known: ReadonlySet<string>): Promise<VersionFact[]> {
  const locks = cached(async (directory) => {
    const resolved: ResolvedVersions = new Map();
    await collectLockfiles(directory, resolved);
    return resolved;
  });
  const facts: VersionFact[] = [];
  const manifests = await repository.read((name) => name === "pyproject.toml" || /^requirements.*\.txt$/.test(name));
  for (const file of manifests) {
    // A wheel index such as `--index-url https://download.pytorch.org/whl/cu121` names the build for the file.
    const indexBuild = /download\.pytorch\.org\/whl\/(cu\d+|cpu)\b/.exec(file.contents)?.[1];
    for (const { name, constraint, line } of pythonDependencies(file)) {
      const purl = `pkg:pypi/${name}`;
      if (!known.has(purl)) continue;
      const exact = EXACT_PYTHON.exec(constraint);
      const locked = exact?.[1] ?? (await lockedVersion(repository.root, file.workspace, name, locks));
      if (locked === undefined) continue;
      const [version = locked, local] = locked.split("+");
      const build = exact?.[2] ?? local ?? (name === "torch" ? indexBuild : undefined);
      facts.push(fact(file, purl, version, line, build === undefined ? {} : { build }));
    }
  }
  return facts;
}

async function bioconductorFacts(repository: Repository, known: ReadonlySet<string>): Promise<VersionFact[]> {
  const facts: VersionFact[] = [];
  for (const file of await repository.read((name) => name === "renv.lock")) {
    const lock = json(file.contents);
    const add = (purl: string, version: unknown, needle: string) => {
      if (known.has(purl) && typeof version === "string") {
        facts.push(fact(file, purl, version, lineOf(file.contents, needle)));
      }
    };
    add("pkg:generic/r", record(lock.R).Version, '"R"');
    add("pkg:generic/bioconductor", record(lock.Bioconductor).Version, '"Bioconductor"');
    for (const [name, entry] of Object.entries(record(lock.Packages))) {
      if (record(entry).Source !== "Bioconductor") continue;
      add(`pkg:bioconductor/${name}`, record(entry).Version, `"${name}"`);
    }
  }
  return facts;
}

const KOTLIN = "pkg:maven/org.jetbrains.kotlin/kotlin-gradle-plugin";
const AGP = "pkg:generic/android/agp";

function gradleBuildFacts(file: RepositoryFile): VersionFact[] {
  const declared = parseGradle(file.contents).flatMap((declaration) => {
    if (declaration.kind === "kotlin-plugin") return [fact(file, KOTLIN, declaration.value, declaration.line)];
    if (declaration.kind !== "dependency") return [];
    const purl = `pkg:maven/${declaration.group}/${declaration.artifact}`;
    return [fact(file, purl, declaration.version, declaration.line)];
  });
  const plugins = parseAndroidSettingsGradle(file.contents).map(({ kind, value, line }) =>
    fact(file, kind === "agp" ? AGP : KOTLIN, value, line),
  );
  return [...declared, ...plugins];
}

function buildFileFacts(file: RepositoryFile): VersionFact[] {
  const name = posix.basename(file.path);
  if (name === "pom.xml") {
    return parsePom(file.contents).flatMap((declaration) =>
      declaration.kind === "dependency"
        ? [fact(file, `pkg:maven/${declaration.group}/${declaration.artifact}`, declaration.version, declaration.line)]
        : [],
    );
  }
  if (name === "gradle-wrapper.properties") {
    const workspace = posix.join(file.workspace, "..", "..");
    return parseWrapper(file.contents).map(({ value, line }) =>
      fact(file, "pkg:generic/gradle", value, line, { workspace }),
    );
  }
  if (name === "libs.versions.toml") {
    const workspace = posix.basename(file.workspace) === "gradle" ? dirname(file.workspace) : file.workspace;
    return parseAndroidLibsVersionsToml(file.contents).map(({ kind, value, line }) =>
      fact(file, kind === "agp" ? AGP : KOTLIN, value, line, { workspace }),
    );
  }
  return gradleBuildFacts(file);
}

const BUILD_FILE =
  /^(?:pom\.xml|(?:build|settings)\.gradle(?:\.kts)?|gradle-wrapper\.properties|libs\.versions\.toml)$/;
const COMPOSE_FILE = /^(?:docker-)?compose[\w.-]*\.ya?ml$/;
const DATABASE_IMAGES: Readonly<Record<string, string>> = {
  "library/postgres": "pkg:generic/postgresql",
  "library/mysql": "pkg:generic/mysql",
};

async function serverFacts(repository: Repository): Promise<VersionFact[]> {
  const files = await repository.read((name) => COMPOSE_FILE.test(name));
  return files.flatMap((file) =>
    parseCompose(file.contents).flatMap((declaration) => {
      const image = declaration.kind === "image" ? parseImageReference(declaration.value) : undefined;
      const purl = image && DATABASE_IMAGES[image.repository];
      const version = /^\d+(?:\.\d+)?/.exec(image?.tag ?? "")?.[0];
      return purl && version ? [fact(file, purl, version, declaration.line, { line: true })] : [];
    }),
  );
}

// A build descriptor states the language level it compiles for, not the JVM that runs the build.
const COMPILE_LEVEL = /(?:\.gradle(?:\.kts)?|pom\.xml)$/;

async function runtimeFacts(root: string, ignored: (path: string) => boolean): Promise<VersionFact[]> {
  const facts: VersionFact[] = [];
  for (const [purl, collector] of [
    ["pkg:generic/nodejs", nodejsDriftCollector],
    ["pkg:generic/python", pythonCollector],
    ["pkg:generic/java", javaCollector],
  ] as const) {
    for (const pin of await collector.collect(root)) {
      if (pin.kind !== "pin" || pin.release === undefined) continue;
      if (ignored(pin.path) || COMPILE_LEVEL.test(pin.path)) continue;
      const location = { path: pin.path, line: pin.line };
      facts.push({
        purl,
        version: pin.release,
        location,
        workspace: dirname(pin.path),
        line: true,
      });
    }
  }
  return facts;
}

/** Every version fact an Ebb table can use. */
export async function collectVersionFacts(
  repository: Repository,
  ignored: (path: string) => boolean,
): Promise<VersionFact[]> {
  const known = tablePurls();
  const builds = (await repository.read((name) => BUILD_FILE.test(name))).flatMap(buildFileFacts);
  const facts = [
    ...(await npmFacts(repository, known)),
    ...(await pythonFacts(repository, known)),
    ...(await bioconductorFacts(repository, known)),
    ...builds.filter(({ purl }) => known.has(purl)),
    ...(await serverFacts(repository)),
    ...(await runtimeFacts(repository.root, ignored)),
  ];
  // A version catalog and a settings file often state the same release; one statement per directory is enough.
  const keyed = facts.map(
    (entry) => [`${entry.workspace} ${entry.purl} ${entry.version} ${entry.build}`, entry] as const,
  );
  return [...new Map(keyed.reverse()).values()].reverse();
}

/** The versions a fact stands for: itself, or both ends of a release line. */
export function versionsOf({ version, line }: VersionFact): string[] {
  if (!line) return [version];
  const parts = version.split(".");
  const rest = Math.max(0, 3 - parts.length);
  return ["0", "999"].map((patch) => [...parts, ...Array.from({ length: rest }, () => patch)].join("."));
}

/**
 * The candidates that apply to `subject`: those stated in its own directory, otherwise in the nearest directory above
 * it, the way version managers and build tools look upwards. A sibling workspace never applies.
 */
export function nearest(subject: VersionFact, candidates: readonly VersionFact[]): VersionFact[] {
  for (let directory = subject.workspace; ; directory = directory.replace(/\/?[^/]+$/, "") || ".") {
    const found = candidates.filter((candidate) => candidate.workspace === directory);
    if (found.length > 0 || directory === ".") return found;
  }
}

export function incompatibility(
  domain: IncompatibilityDomain,
  subject: VersionFact,
  requires: VersionFact,
  constraint: string,
  source: { url: string; title: string },
): Incompatibility {
  const side = ({ purl, version, location }: VersionFact) => ({
    purl,
    version,
    location,
  });
  return {
    domain,
    subject: side(subject),
    requires: side(requires),
    constraint,
    source: { url: source.url, title: source.title },
  };
}
