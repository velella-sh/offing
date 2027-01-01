import { cpSync, mkdirSync, mkdtempSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

const REPO_ROOT = path.resolve(import.meta.dirname, "../..");
const MANIFESTS = new Set([
  "package.json",
  "package-lock.json",
  "npm-shrinkwrap.json",
  "pnpm-lock.yaml",
  "yarn.lock",
  "composer.json",
  "composer.lock",
  "Gemfile",
  "Gemfile.lock",
  "go.mod",
  "go.sum",
  "go.work",
  "pom.xml",
  "build.gradle",
  "build.gradle.kts",
  "build.sbt",
  "gradle.lockfile",
  "pubspec.yaml",
  "pubspec.lock",
  "mix.exs",
  "mix.lock",
  "Cargo.toml",
  "Cargo.lock",
  "pyproject.toml",
  "poetry.lock",
  "Pipfile",
  "Pipfile.lock",
  "requirements.txt",
  "uv.lock",
  "pdm.lock",
  "packages.lock.json",
  "Directory.Packages.props",
  "Package.swift",
  "Package.resolved",
  "Podfile",
  "Podfile.lock",
]);

function scannerRecognizesFixtureName(name) {
  return (
    /dockerfile/iu.test(name) ||
    MANIFESTS.has(name) ||
    name.endsWith(".lock") ||
    name.endsWith(".lockb") ||
    /\.(csproj|fsproj|vbproj)$/u.test(name)
  );
}

function fixtureRealName(storedName) {
  if (!storedName.endsWith(".fixture")) return storedName;
  const segments = storedName.slice(0, -".fixture".length).split(".");
  const image = segments.indexOf("image");
  if (image !== -1) segments[image] = "Dockerfile";
  const realName = segments.join(".");
  return scannerRecognizesFixtureName(realName) ? realName : storedName;
}

function restoreFixtureNames(directory) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const entryPath = path.join(directory, entry.name);
    if (entry.isDirectory()) restoreFixtureNames(entryPath);
    else if (entry.isFile()) {
      const realName = fixtureRealName(entry.name);
      if (realName !== entry.name) renameSync(entryPath, path.join(directory, realName));
    }
  }
}

function materialize(input) {
  const root = mkdtempSync(path.join(tmpdir(), "offing-case-"));
  if (typeof input.fixture === "string") {
    cpSync(path.join(REPO_ROOT, input.fixture), root, { recursive: true });
    restoreFixtureNames(root);
  }
  for (const [name, contents] of Object.entries(input.files ?? {})) {
    const full = path.join(root, name);
    mkdirSync(path.dirname(full), { recursive: true });
    writeFileSync(full, contents);
  }
  return root;
}

async function withRoot(input, callback) {
  const root = materialize(input);
  try {
    return await callback(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function ignoredFor(input) {
  const prefixes = Array.isArray(input.ignored) ? input.ignored : [];
  return (candidate) => prefixes.some((prefix) => candidate === prefix || candidate.startsWith(`${prefix}/`));
}

async function collectorFor(runtime, importOriginal) {
  const mod = await importOriginal("drift/index.js");
  const collector = mod.driftCollectors.find((candidate) => candidate.runtime === runtime);
  if (!collector) throw new Error(`unknown runtime ${runtime}`);
  return collector;
}

async function run(input, importOriginal) {
  switch (input.op) {
    case "collect":
      return withRoot(input, async (root) => {
        const collector = await collectorFor(input.runtime, importOriginal);
        return collector.collect(root);
      });
    case "analyze":
      return withRoot(input, async (root) => {
        const mod = await importOriginal("drift/index.js");
        const collectors =
          typeof input.runtime === "string"
            ? [await collectorFor(input.runtime, importOriginal)]
            : mod.driftCollectors;
        return mod.analyzeDrift(root, collectors);
      });
    case "align": {
      const collector = await collectorFor(input.runtime, importOriginal);
      return collector.align?.(input.pin, input.line, input.release);
    }
    case "compareReleases": {
      const mod = await importOriginal("drift/index.js");
      return mod.compareReleases(input.a, input.b);
    }
    case "gemspec": {
      const mod = await importOriginal("detectors/ruby/parse-gemspec.js");
      return mod.parseGemspec(input.text);
    }
    case "argImages": {
      const mod = await importOriginal("drift/dockerfile-arg.js");
      return mod.argImages(input.text, input.images);
    }
    case "setupVersions": {
      const modules = {
        java: ["drift/java.js", "setupJavaVersions"],
        php: ["drift/php.js", "setupPhpVersions"],
        python: ["drift/python.js", "setupPythonVersions"],
        ruby: ["drift/ruby.js", "setupRubyVersions"],
      };
      const [modulePath, name] = modules[input.runtime];
      const mod = await importOriginal(modulePath);
      return mod[name](input.text);
    }
    case "lineOf": {
      const mod = await importOriginal("compat-check/facts.js");
      return mod.lineOf(input.contents, input.needle);
    }
    case "versionsOf": {
      const mod = await importOriginal("compat-check/facts.js");
      return mod.versionsOf(input.fact);
    }
    case "nearest": {
      const mod = await importOriginal("compat-check/facts.js");
      return mod.nearest(input.subject, input.candidates);
    }
    case "incompatibility": {
      const mod = await importOriginal("compat-check/facts.js");
      return mod.incompatibility(input.domain, input.subject, input.requires, input.constraint, input.source);
    }
    case "fact": {
      const mod = await importOriginal("compat-check/facts.js");
      return mod.fact(input.file, input.purl, input.version, input.line, input.extra ?? {});
    }
    case "tablePurls": {
      const mod = await importOriginal("compat-check/facts.js");
      return [...mod.tablePurls()];
    }
    case "openRepository":
      return withRoot(input, async (root) => {
        const mod = await importOriginal("compat-check/facts.js");
        const repository = await mod.openRepository(root, ignoredFor(input));
        const wanted = Array.isArray(input.wanted) ? new Set(input.wanted) : undefined;
        const files = await repository.read((name) => wanted === undefined || wanted.has(name));
        return {
          paths: repository.paths,
          files: files.map(({ path: filePath, workspace, contents }) => ({
            path: filePath,
            workspace,
            contents,
          })),
        };
      });
    case "collectVersionFacts":
      return withRoot(input, async (root) => {
        const mod = await importOriginal("compat-check/facts.js");
        const repository = await mod.openRepository(root, ignoredFor(input));
        return mod.collectVersionFacts(repository, ignoredFor(input));
      });
    default:
      throw new Error(`unknown drift op ${input.op}`);
  }
}

export { run };
