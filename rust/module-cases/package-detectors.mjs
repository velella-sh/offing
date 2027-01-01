import { createRequire } from "node:module";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

const require = createRequire(path.resolve("rust/.original/package.json"));
const semver = require("semver");

function mapToJson(map) {
  return Object.fromEntries([...map].map(([name, values]) => [name, [...values]]));
}

function versionsJson(lock) {
  return { versions: mapToJson(lock.versions), graph: mapToJson(lock.graph) };
}

function memoryFileSystem(root, files) {
  const entries = Object.entries(files);
  const relative = (absolute) => {
    const normalized = path.posix.normalize(absolute.replaceAll("\\", "/"));
    const base = path.posix.normalize(root.replaceAll("\\", "/"));
    if (normalized === base) return "";
    return normalized.startsWith(`${base}/`) ? normalized.slice(base.length + 1) : normalized;
  };
  return {
    async readDirectory(absolute) {
      const directory = relative(absolute);
      const prefix = directory === "" ? "" : `${directory}/`;
      const children = new Map();
      for (const [name] of entries) {
        if (!name.startsWith(prefix)) continue;
        const rest = name.slice(prefix.length);
        if (!rest) continue;
        const slash = rest.indexOf("/");
        if (slash === -1) children.set(rest, children.get(rest) ?? false);
        else children.set(rest.slice(0, slash), true);
      }
      return [...children].map(([name, isDirectory]) => ({
        name,
        isDirectory: () => isDirectory,
        isFile: () => !isDirectory,
      }));
    },
    async readText(absolute) {
      const name = relative(absolute);
      if (!Object.hasOwn(files, name)) throw new Error(`missing memory file ${name}`);
      return files[name];
    },
    async size(absolute) {
      const name = relative(absolute);
      if (!Object.hasOwn(files, name)) throw new Error(`missing memory file ${name}`);
      return Buffer.byteLength(files[name], "utf8");
    },
  };
}

async function withTempFiles(files, run) {
  const root = mkdtempSync(path.join(tmpdir(), "offing-package-fixture-"));
  try {
    for (const [name, contents] of Object.entries(files ?? {})) {
      const file = path.join(root, name);
      mkdirSync(path.dirname(file), { recursive: true });
      writeFileSync(file, contents);
    }
    return await run(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

export async function run(input, importOriginal) {
  switch (input.op) {
    case "lockgraph": {
      const mod = await importOriginal("upgrade/lock-graph.js");
      if (input.fn === "object") return mod.object(input.value);
      if (input.fn === "list") return mod.list(input.value);
      if (input.fn === "sections") return mod.sections(input.entry, input.names);
      if (input.fn === "lockedChain") {
        const graph = input.graph ?? {};
        const edges = new Map(Object.entries(graph.edges ?? {}).map(([name, items]) => [name, new Set(items)]));
        const labels = new Map(Object.entries(graph.labels ?? {}));
        return mod.lockedChain({ edges, roots: graph.roots ?? [], labels }, input.id) ?? undefined;
      }
      throw new Error(`unknown lockgraph function ${input.fn}`);
    }
    case "mentions": {
      const mod = await importOriginal("usage/mentions.js");
      if (input.fn === "usageText") return mod.usageText(input.name, input.contents);
      if (input.fn === "pattern") return mod.mentionPattern(input.packageName, input.file).test(input.text);
      if (input.fn === "scan") {
        const remember = (mentions) => {
          const result = {};
          for (const [name, list] of mentions) {
            result[name] = list.map((entry) => ({ location: { path: entry.location.path } }));
          }
          return result;
        };
        if (input.memoryFiles) {
          const fileSystem = memoryFileSystem(input.root ?? "/mem", input.memoryFiles);
          const mentions = await mod.packageMentions(input.root ?? "/mem", new Set(input.names), fileSystem);
          return remember(mentions);
        }
        return withTempFiles(input.files, async (root) => {
          const mentions = await mod.packageMentions(root, new Set(input.names));
          return remember(mentions);
        });
      }
      throw new Error(`unknown mentions function ${input.fn}`);
    }
    case "npm.specifiers": {
      const mod = await importOriginal("detectors/npm/specifiers.js");
      return mod.importSpecifiers(input.source, input.language);
    }
    case "deno.analyze": {
      const mod = await importOriginal("detectors/deno/index.js");
      return withTempFiles(input.files, (root) => new mod.DenoDetector().analyze({ root }));
    }
    case "go.analyze": {
      const mod = await importOriginal("detectors/go/index.js");
      return withTempFiles(input.files, (root) => new mod.GoDetector().analyze({ root }));
    }
    case "rust.analyze": {
      const mod = await importOriginal("detectors/rust/index.js");
      return withTempFiles(input.files, (root) => new mod.RustDetector().analyze({ root }));
    }
    case "php.analyze": {
      const mod = await importOriginal("detectors/php/index.js");
      return withTempFiles(input.files, (root) => new mod.PhpDetector().analyze({ root }));
    }
    case "python.analyze": {
      const mod = await importOriginal("detectors/python/index.js");
      return withTempFiles(input.files, (root) => new mod.PythonDetector().analyze({ root }));
    }
    case "npm.analyze": {
      const mod = await importOriginal("detectors/npm/index.js");
      return withTempFiles(input.files, (root) => new mod.NpmDetector().analyze({ root }));
    }
    case "composer.analyze": {
      const mod = await importOriginal("upgrade/composer-lock.js");
      if (input.files) {
        return withTempFiles(input.files, (root) => mod.composerLockAnalyzer.analyze(root, input.target));
      }
      return mod.composerLockAnalyzer.analyze(input.root, input.target);
    }
    case "deno.parse": {
      const mod = await importOriginal("detectors/deno/parse.js");
      const tool = await importOriginal("detectors/deno/parse-tool-versions.js");
      if (input.fn === "parseToolVersions") return tool.parseToolVersions(input.text);
      return mod[input.fn](input.text);
    }
    case "rust.parse": {
      const cargoToml = await importOriginal("detectors/rust/parse-cargo-toml.js");
      const cargoLock = await importOriginal("detectors/rust/parse-cargo-lock.js");
      const toolchain = await importOriginal("detectors/rust/parse-rust-toolchain.js");
      if (input.fn === "parseCargoToml") return cargoToml.parseCargoToml(input.text);
      if (input.fn === "parseCargoLock") return cargoLock.parseCargoLock(input.text);
      return toolchain.parseRustToolchain(input.text);
    }
    case "php.parse": {
      const mods = {
        parseComposerJson: "detectors/php/parse-composer-json.js",
        parseComposerLock: "detectors/php/parse-composer-lock.js",
        parsePhpVersion: "detectors/php/parse-php-runtime.js",
        parseToolVersions: "detectors/php/parse-php-runtime.js",
        parseDrupalInfo: "detectors/php/parse-drupal-info.js",
        parseWordPressReadme: "detectors/php/parse-wordpress.js",
        parseWordPressPlugin: "detectors/php/parse-wordpress.js",
        parseWordPressVersion: "detectors/php/parse-wordpress.js",
      };
      const mod = await importOriginal(mods[input.fn]);
      return mod[input.fn](input.text) ?? undefined;
    }
    case "php.constraint": {
      const mod = await importOriginal("detectors/php/parse-php-constraint.js");
      return mod.allowedPhpLines(input.constraint) ?? undefined;
    }
    case "composer": {
      const mod = await importOriginal("upgrade/composer-lock.js");
      if (input.fn === "parsePhpVersion") return mod.parsePhpVersion(input.text) ?? undefined;
      if (input.fn === "matches") return mod.matchesComposerConstraint(input.constraint, input.version) ?? undefined;
      throw new Error(`unknown composer function ${input.fn}`);
    }
    case "python": {
      const shared = await importOriginal("detectors/python/shared.js");
      const classifiers = await importOriginal("detectors/python/classifiers.js");
      const ini = await importOriginal("detectors/python/parse-ini.js");
      const notebook = await importOriginal("detectors/python/parse-notebook.js");
      const script = await importOriginal("detectors/python/script-block.js");
      const pyproject = await importOriginal("detectors/python/parse-pyproject.js");
      const requirements = await importOriginal("detectors/python/parse-requirements.js");
      const lockfiles = await importOriginal("detectors/python/parse-lockfiles.js");
      switch (input.fn) {
        case "normalizePackageName":
          return shared.normalizePackageName(input.value);
        case "lineContaining":
          return shared.lineContaining(input.contents, input.needle);
        case "keyDeclarationLine":
          return shared.keyDeclarationLine(input.contents, input.key);
        case "parseRequirement":
          return shared.parseRequirement(input.value) ?? undefined;
        case "parseTomlDocument":
          return shared.parseTomlDocument(input.text) ?? undefined;
        case "parsedClassifierLists":
          return classifiers.parsedClassifierLists(input.text);
        case "pythonClassifierVersion":
          return classifiers.pythonClassifierVersion(input.value) ?? undefined;
        case "toxPythonVersions":
          return [...ini.toxPythonVersions(input.value)];
        case "collectIniRuntime":
          return ini.collectIniRuntime(input.path, input.contents, input.name);
        case "parseNotebook":
          return notebook.parseNotebook(input.text) ?? undefined;
        case "scriptBlock": {
          const block = script.scriptBlock(input.text);
          return block === undefined ? undefined : { block, toml: script.scriptToml(block) };
        }
        case "parsePyprojectRuntime": {
          const document = shared.parseTomlDocument(input.text);
          if (document === undefined) return undefined;
          return pyproject.collectPyprojectRuntime(input.path, input.text, document);
        }
        case "parsePyprojectDependencies": {
          const document = shared.parseTomlDocument(input.text);
          if (document === undefined) return undefined;
          const dependencies = new Map();
          const resolved = new Map();
          pyproject.collectPyprojectDependencies(input.path, input.text, document, dependencies, resolved);
          return {
            dependencies: Object.fromEntries([...dependencies].map(([name, value]) => [name, value])),
            resolved: mapToJson(resolved),
          };
        }
        case "collectRequirements": {
          const dependencies = new Map();
          const resolved = new Map();
          requirements.collectRequirementsFile(input.path, input.text, dependencies, resolved);
          return {
            dependencies: Object.fromEntries([...dependencies].map(([name, value]) => [name, value])),
            resolved: mapToJson(resolved),
          };
        }
        default:
          throw new Error(`unknown python operation ${input.fn}`);
      }
    }
    case "python.collectLockfiles": {
      const lockfiles = await importOriginal("detectors/python/parse-lockfiles.js");
      const root = mkdtempSync(path.join(tmpdir(), "offing-package-lock-"));
      try {
        for (const [name, text] of Object.entries(input.files)) writeFileSync(path.join(root, name), text);
        const resolved = new Map();
        await lockfiles.collectLockfiles(root, resolved);
        return mapToJson(resolved);
      } finally {
        rmSync(root, { recursive: true, force: true });
      }
    }
    case "npm.lock": {
      const mod = await importOriginal("detectors/npm/lockfiles/index.js");
      return versionsJson(mod.parseLockContents(input.lockfiles));
    }
    case "npm.semver": {
      switch (input.fn) {
        case "valid":
          return semver.valid(input.value) ?? undefined;
        case "validRange":
          return semver.validRange(input.value) ?? undefined;
        case "satisfies":
          return semver.satisfies(input.version, input.range);
        case "compare":
          return semver.compare(input.left, input.right);
        case "minVersion":
          return semver.minVersion(input.range)?.version ?? undefined;
        case "intersects":
          return semver.intersects(input.left, input.right);
        default:
          throw new Error(`unknown semver operation ${input.fn}`);
      }
    }
    default:
      throw new Error(`unknown package detector op ${input.op}`);
  }
}
