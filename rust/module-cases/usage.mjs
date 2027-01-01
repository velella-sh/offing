import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

function clean(value) {
  if (value === undefined) return undefined;
  if (Array.isArray(value)) return value.map((item) => (item === undefined ? null : clean(item)));
  if (value && typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value)
        .filter(([, item]) => item !== undefined)
        .map(([key, item]) => [key, clean(item)]),
    );
  }
  return value;
}

async function withFiles(files, run) {
  const root = await mkdtemp(join(tmpdir(), "offing-usage-module-"));
  try {
    for (const [path, contents] of Object.entries(files ?? {})) {
      const target = join(root, path);
      await mkdir(dirname(target), { recursive: true });
      await writeFile(target, contents);
    }
    return await run(root);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
}

async function maskLines(importOriginal, lines, language) {
  const { maskCodeLine } = await importOriginal("usage/masking.js");
  const state = { blockComment: false };
  return lines.map((line) => maskCodeLine(line, language, state));
}

export async function run(input, importOriginal) {
  const answer = await runRaw(input, importOriginal);
  return answer === undefined ? undefined : clean(answer);
}

async function runRaw(input, importOriginal) {
  const load = (name) => importOriginal(`${name}.js`);
  switch (input.op) {
    case "mask": {
      return maskLines(importOriginal, input.lines, input.language);
    }
    case "imports": {
      const { fileImports } = await load("usage/import-readers");
      const masked = await maskLines(importOriginal, input.lines, input.language);
      let uses;
      if (input.language === "php") {
        const { phpUses } = await load("usage/php");
        uses = phpUses(input.lines, masked);
      }
      return fileImports(input.language, input.lines, masked, uses);
    }
    case "js.imports": {
      const { javascriptImports } = await load("usage/javascript-imports");
      return input.lines.flatMap((line, index) => javascriptImports(line, index + 1));
    }
    case "ruby.invocations": {
      const { rubyInvocations } = await load("usage/ruby-invocations");
      const masked = await maskLines(importOriginal, input.lines, "ruby");
      return rubyInvocations(input.lines, masked);
    }
    case "ruby.aliases": {
      const { rubyAliases } = await load("usage/ruby");
      const masked = await maskLines(importOriginal, input.lines, "ruby");
      return rubyAliases(masked);
    }
    case "ruby.receivers": {
      const { rubyReceivers } = await load("usage/ruby");
      return rubyReceivers(input.target, input.aliases);
    }
    case "php.uses": {
      const { phpUses } = await load("usage/php");
      const masked = await maskLines(importOriginal, input.lines, "php");
      return phpUses(input.lines, masked);
    }
    case "php.requires": {
      const { phpRequires } = await load("usage/php");
      const masked = await maskLines(importOriginal, input.lines, "php");
      return phpRequires(input.lines, masked);
    }
    case "php.variableCalls": {
      const { phpVariableCalls } = await load("usage/php");
      const masked = await maskLines(importOriginal, input.lines, "php");
      return phpVariableCalls(input.lines, masked);
    }
    case "php.callForms": {
      const { phpCallForms } = await load("usage/php");
      return phpCallForms(input.target, input.aliases);
    }
    case "rust.imports": {
      const { rustImports } = await load("usage/rust");
      const masked = await maskLines(importOriginal, input.lines, "rust");
      return rustImports(input.lines, masked);
    }
    case "dart.imports": {
      const { dartImports } = await load("usage/dart");
      const masked = await maskLines(importOriginal, input.lines, "dart");
      return dartImports(input.lines, masked);
    }
    case "moduleMatches": {
      const { moduleMatches } = await load("usage/module-matches");
      return moduleMatches(input.actual, input.expected, input.language);
    }
    case "configKeyMatch": {
      const { configKeyMatch } = await load("usage/config-keys");
      return configKeyMatch(input.line, input.matcher) ?? null;
    }
    case "impactFor": {
      const { impactFor } = await load("usage/impact");
      return impactFor(input.usages);
    }
    case "checkoutIgnored": {
      const { checkoutSourceIgnored } = await load("usage/checkout");
      return checkoutSourceIgnored(input.path);
    }
    case "guard": {
      const { analyzeGuardSymbols } = await load("usage/parsers");
      return analyzeGuardSymbols(input.path, input.source);
    }
    case "analyze.js": {
      const { analyzeJavaScriptFile } = await load("usage/javascript");
      const result = await analyzeJavaScriptFile(
        { path: input.path, language: input.language ?? "javascript", source: input.source },
        input.contracts,
      );
      if (result === undefined) return undefined;
      return {
        entries: [...result.entries()],
        ...(result.analysisCapped ? { analysisCapped: true } : {}),
      };
    }
    case "analyze.py": {
      const { analyzePythonFile } = await load("usage/python");
      const result = await analyzePythonFile(
        { path: input.path, language: "python", source: input.source },
        input.contracts,
      );
      if (result === undefined) return undefined;
      return {
        entries: [...result.entries()],
        ...(result.analysisCapped ? { analysisCapped: true } : {}),
      };
    }
    case "source": {
      const { analyzeSourceUsage } = await load("source-usage");
      return withFiles(input.files, async (root) => {
        const skips = [];
        const options = {};
        if (input.parser === false) options.parser = false;
        if (input.collectSkips) options.skips = skips;
        const analyses = await analyzeSourceUsage(root, input.contracts, options);
        return { analyses, skips };
      });
    }
    case "dynamic": {
      const mod = await load("source-usage");
      const fn = {
        ruby: mod.findRubyDynamicReferences,
        php: mod.findPhpDynamicReferences,
        dart: mod.findDartDynamicReferences,
        swift: mod.findSwiftDynamicReferences,
      }[input.language];
      return withFiles(input.files, async (root) => fn(root));
    }
    case "detectorInputs": {
      const mod = await load("detector-inputs");
      if (input.call === "trim") return mod.trimTrailingSlashes(input.value);
      if (input.call === "declares") return mod.declaresInput(input.inputs, input.path);
      if (input.call === "sparse") return mod.detectorSparsePatterns(input.declarations);
      throw new Error("unknown detectorInputs call");
    }
    case "engineHelpers": {
      const mod = await load("engine/detect");
      if (input.call === "buildRepoFileIndex") {
        const index = mod.buildRepoFileIndex(input.repoFiles);
        return {
          byBaseName: [...index.byBaseName.entries()],
          byExtension: [...index.byExtension.entries()],
          all: index.all,
        };
      }
      if (input.call === "fingerprintsEqual") return mod.fingerprintsEqual(input.recorded, input.live);
      if (input.call === "contentHashesEqual") return mod.contentHashesEqual(input.recorded, input.live);
      if (input.call === "defaultConfidence") return mod.defaultConfidence(input.finding);
      if (input.call === "shouldDisable") return mod.shouldDisableCacheForDetector(input.detector);
      throw new Error("unknown engineHelpers call");
    }
    case "diffHelpers": {
      const mod = await load("diff");
      if (input.call === "parseRange") return mod.parseRange(input.range);
      if (input.call === "compareFindings") return mod.compareFindings(input.base, input.head);
      if (input.call === "renderDiffText") return mod.renderDiffText(input.result);
      if (input.call === "stderrMessage") {
        let error = input.error;
        if (error && error.buffer) error = { stderr: Buffer.from(error.buffer) };
        return mod.stderrMessage(error) ?? null;
      }
      throw new Error("unknown diffHelpers call");
    }
    case "kube": {
      const mod = await load("kube-target");
      if (input.call === "newestAllowed") return mod.newestAllowed(input.constraint) ?? null;
      throw new Error("unknown kube call");
    }
    case "cleEvents": {
      const { matchingCleEvents } = await load("cle-ingest");
      return matchingCleEvents(input.document, input.purl, input.version, input.asOf);
    }
    default:
      throw new Error(`unknown usage fixture op: ${input.op}`);
  }
}
