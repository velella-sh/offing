import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

async function withTempFiles(files, run) {
  const root = mkdtempSync(path.join(tmpdir(), "offing-runtime-fixture-"));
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

function text(input, key = "text") {
  if (typeof input[key] !== "string") throw new Error(`input ${key} must be a string`);
  return input[key];
}

async function detector(modulePath, className, input, importOriginal) {
  const mod = await importOriginal(modulePath);
  const rules = Array.isArray(input.rules) ? input.rules : undefined;
  const instance = rules ? new mod[className](async () => rules) : new mod[className]();
  return withTempFiles(input.files, (root) => instance.analyze({ root }));
}

async function parse(input, importOriginal) {
  switch (input.op) {
    case "android.mask": {
      const mod = await importOriginal("detectors/android/gradle-scan.js");
      return mod.maskGradleSource(text(input)) ?? undefined;
    }
    case "android.buildGradle": {
      const mod = await importOriginal("detectors/android/parse-build-gradle.js");
      return mod.parseAndroidBuildGradle(text(input));
    }
    case "android.settingsGradle": {
      const mod = await importOriginal("detectors/android/parse-settings-gradle.js");
      return mod.parseAndroidSettingsGradle(text(input));
    }
    case "android.libsToml": {
      const mod = await importOriginal("detectors/android/parse-libs-versions-toml.js");
      return mod.parseAndroidLibsVersionsToml(text(input));
    }
    case "dotnet.globalJson": {
      const mod = await importOriginal("detectors/dotnet/parse-global-json.js");
      return mod.parseGlobalJson(text(input));
    }
    case "dotnet.msbuild": {
      const mod = await importOriginal("detectors/dotnet/parse-msbuild.js");
      return mod.parseMsbuild(text(input));
    }
    case "dotnet.packagesLock": {
      const mod = await importOriginal("detectors/dotnet/parse-packages-lock.js");
      return mod.parsePackagesLock(text(input));
    }
    case "dotnet.targetVersion": {
      const mod = await importOriginal("detectors/dotnet/index.js");
      return mod.targetVersion(text(input));
    }
    case "java.pom": {
      const mod = await importOriginal("detectors/java/parse-pom.js");
      return mod.parsePom(text(input));
    }
    case "java.xml": {
      const mod = await importOriginal("detectors/java/xml.js");
      return mod.parseXml(text(input)) ?? undefined;
    }
    case "java.gradle": {
      const mod = await importOriginal("detectors/java/parse-gradle.js");
      const catalogMod = await importOriginal("detectors/java/parse-catalog.js");
      const catalog = typeof input.catalog === "string" ? catalogMod.parseCatalogIndex(input.catalog) : undefined;
      return mod.parseGradle(text(input), catalog);
    }
    case "java.wrapper": {
      const mod = await importOriginal("detectors/java/parse-wrapper.js");
      return mod.parseWrapper(text(input));
    }
    case "java.javaVersion": {
      const mod = await importOriginal("detectors/java/parse-pins.js");
      return mod.parseJavaVersion(text(input));
    }
    case "java.sdkmanrc": {
      const mod = await importOriginal("detectors/java/parse-pins.js");
      return mod.parseSdkmanrc(text(input));
    }
    case "java.toolVersions": {
      const mod = await importOriginal("detectors/java/parse-pins.js");
      return mod.parseToolVersions(text(input));
    }
    case "java.catalog": {
      const mod = await importOriginal("detectors/java/parse-catalog.js");
      return mod.parseCatalog(text(input));
    }
    case "ruby.runtime": {
      const mod = await importOriginal("detectors/ruby/parse-ruby-runtime.js");
      return mod.parseRubyVersion(text(input));
    }
    case "ruby.toolVersions": {
      const mod = await importOriginal("detectors/ruby/parse-ruby-runtime.js");
      return mod.parseToolVersions(text(input));
    }
    case "ruby.requirement": {
      const mod = await importOriginal("detectors/ruby/parse-ruby-requirement.js");
      return mod.allowedRubyLines(input.requirements) ?? undefined;
    }
    case "ruby.gemfile": {
      const mod = await importOriginal("detectors/ruby/parse-gemfile.js");
      return mod.parseGemfile(text(input));
    }
    case "ruby.gemfileLock": {
      const mod = await importOriginal("detectors/ruby/parse-gemfile-lock.js");
      return mod.parseGemfileLock(text(input));
    }
    case "scala.version": {
      const mod = await importOriginal("detectors/scala/parse-scala-version.js");
      return mod.parseScalaVersion(text(input));
    }
    case "scala.buildSbt": {
      const mod = await importOriginal("detectors/scala/parse-build-sbt.js");
      return mod.parseBuildSbt(text(input));
    }
    case "scala.buildProperties": {
      const mod = await importOriginal("detectors/scala/parse-build-properties.js");
      return mod.parseBuildProperties(text(input));
    }
    case "android.analyze":
      return detector("detectors/android/index.js", "AndroidDetector", input, importOriginal);
    case "dotnet.analyze":
      return detector("detectors/dotnet/index.js", "DotnetDetector", input, importOriginal);
    case "java.analyze":
      return detector("detectors/java/index.js", "JavaDetector", input, importOriginal);
    case "ruby.analyze":
      return detector("detectors/ruby/index.js", "RubyDetector", input, importOriginal);
    case "scala.analyze":
      return detector("detectors/scala/index.js", "ScalaDetector", input, importOriginal);
    default:
      throw new Error(`unknown runtime op ${input.op}`);
  }
}

export async function run(input, importOriginal) {
  return parse(input, importOriginal);
}
