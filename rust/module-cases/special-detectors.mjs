import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

async function withTempFiles(files, run) {
  const root = mkdtempSync(path.join(tmpdir(), "offing-special-fixture-"));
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

async function loadOriginal(importOriginal, relative) {
  return importOriginal(relative);
}

export async function run(input, importOriginal) {
  switch (input.op) {
    case "browser.parse": {
      const mod = await loadOriginal(importOriginal, "detectors/browser-extensions/parse.js");
      return mod.parseBrowserExtensions(input.text) ?? undefined;
    }
    case "browser.analyze": {
      const mod = await loadOriginal(importOriginal, "detectors/browser-extensions.js");
      return withTempFiles(input.files, (root) => mod.browserExtensionsDetector.scan({ root }));
    }
    case "cpp.parseCmake": {
      const mod = await loadOriginal(importOriginal, "detectors/cpp/parse-cmakelists.js");
      return mod.parseCmakeLists(input.text);
    }
    case "cpp.parseConanTxt": {
      const mod = await loadOriginal(importOriginal, "detectors/cpp/parse-conan.js");
      return mod.parseConanfileTxt(input.text);
    }
    case "cpp.parseConanPy": {
      const mod = await loadOriginal(importOriginal, "detectors/cpp/parse-conan.js");
      return mod.parseConanfilePy(input.text);
    }
    case "cpp.analyze": {
      const mod = await loadOriginal(importOriginal, "detectors/cpp/index.js");
      const detector = input.rules ? new mod.CppDetector(async () => input.rules) : new mod.CppDetector();
      return withTempFiles(input.files, (root) => detector.analyze({ root }));
    }
    case "dart.constraint": {
      const mod = await loadOriginal(importOriginal, "detectors/dart/parse-dart-constraint.js");
      return mod.allowedDartLines(input.text) ?? undefined;
    }
    case "dart.parseFvmrc": {
      const mod = await loadOriginal(importOriginal, "detectors/dart/parse-fvm.js");
      return mod.parseFvmrc(input.text);
    }
    case "dart.parseFvmConfig": {
      const mod = await loadOriginal(importOriginal, "detectors/dart/parse-fvm.js");
      return mod.parseFvmConfigJson(input.text);
    }
    case "dart.parsePubspec": {
      const mod = await loadOriginal(importOriginal, "detectors/dart/parse-pubspec.js");
      return mod.parsePubspec(input.text);
    }
    case "dart.parsePubspecLock": {
      const mod = await loadOriginal(importOriginal, "detectors/dart/parse-pubspec-lock.js");
      return mod.parsePubspecLock(input.text);
    }
    case "dart.analyze": {
      const mod = await loadOriginal(importOriginal, "detectors/dart/index.js");
      const detector = input.rules ? new mod.DartDetector(async () => input.rules) : new mod.DartDetector();
      return withTempFiles(input.files, (root) => detector.analyze({ root }));
    }
    case "elixir.parseToolVersions": {
      const mod = await loadOriginal(importOriginal, "detectors/elixir/parse-elixir-runtime.js");
      if (input.fn === "elixirVersion") return mod.elixirVersion(input.text);
      if (input.fn === "otp") return mod.otpFromElixirPin(input.text) ?? undefined;
      return mod.parseToolVersions(input.text);
    }
    case "elixir.parseMixExs": {
      const mod = await loadOriginal(importOriginal, "detectors/elixir/parse-mix-exs.js");
      return mod.parseMixExs(input.text);
    }
    case "elixir.parseMixLock": {
      const mod = await loadOriginal(importOriginal, "detectors/elixir/parse-mix-lock.js");
      return mod.parseMixLock(input.text);
    }
    case "elixir.analyze": {
      const mod = await loadOriginal(importOriginal, "detectors/elixir/index.js");
      const detector = input.rules ? new mod.ElixirDetector(async () => input.rules) : new mod.ElixirDetector();
      return withTempFiles(input.files, (root) => detector.analyze({ root }));
    }
    case "game.parse": {
      const mod = await loadOriginal(
        importOriginal,
        input.fn === "unity" ? "detectors/game-engines/parse-unity.js" : "detectors/game-engines/parse-godot.js",
      );
      return input.fn === "unity" ? mod.parseUnityVersion(input.text) : mod.parseGodotProject(input.text);
    }
    case "game.analyze": {
      const mod = await loadOriginal(importOriginal, "detectors/game-engines.js");
      return withTempFiles(input.files, (root) => mod.gameEnginesDetector.scan({ root }));
    }
    case "more.parse": {
      const mod = await loadOriginal(importOriginal, "detectors/more-languages/parse.js");
      switch (input.fn) {
        case "rockspec":
          return mod.parseRockspec(input.text);
        case "cpanfile":
          return mod.parseCpanfile(input.text);
        case "stack":
          return mod.parseStackYaml(input.text);
        case "cabal":
          return mod.parseCabal(input.text);
        case "juliaProject":
          return mod.parseJuliaProject(input.text);
        case "juliaManifest":
          return mod.parseJuliaManifest(input.text);
        default:
          throw new Error(`unknown more parse ${input.fn}`);
      }
    }
    case "more.analyze": {
      const mod = await loadOriginal(importOriginal, "detectors/more-languages.js");
      return withTempFiles(input.files, (root) => mod.moreLanguagesDetector.scan({ root }));
    }
    case "swift.parse": {
      switch (input.fn) {
        case "swiftVersion": {
          const mod = await loadOriginal(importOriginal, "detectors/swift/parse-swift-toolchain.js");
          return mod.parseSwiftVersion(input.text);
        }
        case "xcodeVersion": {
          const mod = await loadOriginal(importOriginal, "detectors/swift/parse-swift-toolchain.js");
          return mod.parseXcodeVersion(input.text);
        }
        case "packageSwift": {
          const mod = await loadOriginal(importOriginal, "detectors/swift/parse-package-swift.js");
          return mod.parsePackageSwift(input.text);
        }
        case "packageResolved": {
          const mod = await loadOriginal(importOriginal, "detectors/swift/parse-package-resolved.js");
          return mod.parsePackageResolved(input.text);
        }
        case "xcodeProject": {
          const mod = await loadOriginal(importOriginal, "detectors/swift/parse-xcode-project.js");
          return mod.parseXcodeProjectIOSDeploymentTargets(input.text);
        }
        case "stripComments": {
          const mod = await loadOriginal(importOriginal, "detectors/swift/parse-package-swift.js");
          return mod.stripBlockComments(input.text);
        }
        case "maskStrings": {
          const mod = await loadOriginal(importOriginal, "detectors/swift/parse-package-swift.js");
          return mod.blankStringsAndLineComments(input.text);
        }
        default:
          throw new Error(`unknown swift parse ${input.fn}`);
      }
    }
    case "swift.packageKey": {
      // The baseline module keeps packageKey private; this is its exact formula over Node's WHATWG URL.
      let parsed;
      try {
        parsed = new URL(input.url);
      } catch {
        return undefined;
      }
      if (parsed.protocol !== "https:" && parsed.protocol !== "http:") return undefined;
      const path = parsed.pathname.replace(/\/+$/, "").replace(/\.git$/i, "");
      if (path === "") return undefined;
      return `pkg:swift/${`${parsed.host}${path}`.toLowerCase()}`;
    }
    case "swift.analyze": {
      const mod = await loadOriginal(importOriginal, "detectors/swift/index.js");
      const detector = input.rules ? new mod.SwiftDetector(async () => input.rules) : new mod.SwiftDetector();
      return withTempFiles(input.files, (root) => detector.analyze({ root }));
    }
    case "dartSdk": {
      const mod = await loadOriginal(importOriginal, "upgrade/dart-sdk.js");
      switch (input.fn) {
        case "parseTargetVersion":
          return mod.parseTargetVersion(input.text) ?? undefined;
        case "matchesConstraint":
          return mod.matchesDartConstraint(input.version, input.constraint);
        case "applies":
          return withTempFiles(input.files, (root) => mod.dartSdkAnalyzer.applies(root));
        case "analyze":
          return withTempFiles(input.files, (root) => mod.dartSdkAnalyzer.analyze(root, input.target));
        default:
          throw new Error(`unknown dartSdk fn ${input.fn}`);
      }
    }
    default:
      throw new Error(`unknown special detector op ${input.op}`);
  }
}
