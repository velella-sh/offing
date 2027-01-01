import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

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
  const root = mkdtempSync(path.join(tmpdir(), "offing-codemod-module-"));
  try {
    for (const [name, contents] of Object.entries(files ?? {})) {
      const full = path.join(root, name);
      mkdirSync(path.dirname(full), { recursive: true });
      writeFileSync(full, contents);
    }
    return await run(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function compactFinding(finding, reason) {
  return clean({
    id: finding.id,
    ruleId: finding.ruleId,
    detector: finding.detector,
    title: finding.title,
    summary: finding.summary,
    severity: finding.severity,
    confidence: finding.confidence,
    location: finding.location,
    reason,
  });
}

function resultFor(files, root, input) {
  return {
    schemaVersion: 1,
    root,
    scannedAt: input.scannedAt ?? "2026-01-01T00:00:00.000Z",
    ...(input.asOf !== undefined ? { asOf: input.asOf } : {}),
    findings: input.findings ?? [],
    diagnostics: [],
  };
}

const FIXERS = {
  "dockerfile-legacy": ["fix/codemods/dockerfile-legacy.js", "dockerfileLegacyFixer"],
  "node-buffer": ["fix/codemods/node-buffer.js", "nodeBufferFixer"],
  "node-renames": ["fix/codemods/node-renames.js", "nodeRenamesFixer"],
  "php-8": ["fix/codemods/php-8.js", "php8Fixer"],
  "python-imp": ["fix/codemods/python-imp.js", "pythonImpFixer"],
  "python-renames": ["fix/codemods/python-renames.js", "pythonRenamesFixer"],
  "python-utcnow": ["fix/codemods/python-utcnow.js", "pythonUtcnowFixer"],
};

async function planFixer(input, importOriginal) {
  const [file, name] = FIXERS[input.fixer];
  const mod = await importOriginal(file);
  return withFiles(input.files, async (root) => {
    const result = resultFor(input.files, root, input);
    const refusals = [];
    const patches = await mod[name].plan(result, (finding, reason) => {
      refusals.push(compactFinding(finding, reason));
    });
    return clean({ patches, refusals });
  });
}

async function op(input, importOriginal) {
  switch (input.op) {
    case "edits.apply": {
      const mod = await importOriginal("fix/codemods/shared/edits.js");
      return mod.applyEdits(input.source, input.edits);
    }
    case "edits.diff": {
      const mod = await importOriginal("fix/codemods/shared/edits.js");
      return mod.diffFor(input.path, input.before, input.after) ?? undefined;
    }
    case "edits.patch": {
      const mod = await importOriginal("fix/codemods/shared/edits.js");
      return mod.patchFor(input.path, input.before, input.edits, input.combine ?? false) ?? undefined;
    }
    case "edits.compose": {
      const mod = await importOriginal("fix/codemods/shared/edits.js");
      const patches = input.items.map((item) => {
        const patch = mod.patchFor(item.path, item.before, item.edits, item.combine ?? false);
        return patch ? mod.labelPatch(patch, item.fixer) : undefined;
      });
      if (patches.some((patch) => patch === undefined)) return undefined;
      return mod.composePatches(patches);
    }
    case "source.resolve": {
      const mod = await importOriginal("fix/codemods/shared/source.js");
      return {
        value: mod.insideRepository(input.root, input.path) ?? null,
        normalized: path.posix.resolve(input.root, input.path),
        relative: path.posix.relative(input.root, path.posix.resolve(input.root, input.path)),
      };
    }
    case "source.relative-cwd": {
      const target = path.posix.resolve("", input.target);
      return { value: { relative: path.posix.relative(input.from, target) } };
    }
    case "parse.source": {
      const { parseSource } = await importOriginal("usage/tree-sitter.js");
      const tree = await parseSource(input.grammar, input.source);
      if (!tree) return undefined;
      try {
        return { error: tree.rootNode.hasError, sexp: tree.rootNode.toString() };
      } finally {
        tree.delete();
      }
    }
    case "source.locate": {
      const mod = await importOriginal("fix/codemods/shared/source.js");
      return {
        offset: mod.offsetOf(input.source, input.line, input.column),
        located: mod.locate(input.source, input.offset),
      };
    }
    case "source.newline": {
      const mod = await importOriginal("fix/codemods/shared/source.js");
      return mod.newlineReason(input.text, input.noun) ?? undefined;
    }
    case "packages.npm":
      return (await importOriginal("fix/codemods/packages/npm.js")).npmManifestEdit(
        input.source,
        input.from,
        input.to,
        input.vers,
      );
    case "packages.requirements":
      return (await importOriginal("fix/codemods/packages/python.js")).requirementsManifestEdit(
        input.source,
        input.from,
        input.to,
        input.vers,
      );
    case "packages.pyproject":
      return (await importOriginal("fix/codemods/packages/python.js")).pyprojectManifestEdit(
        input.source,
        input.from,
        input.to,
        input.vers,
      );
    case "packages.script":
      return (await importOriginal("fix/codemods/packages/python.js")).scriptManifestEdit(
        input.source,
        input.from,
        input.to,
        input.vers,
      );
    case "packages.specifier":
      return (await importOriginal("fix/codemods/packages/specifiers.js")).specifierEdit(
        input.source,
        input.from,
        input.to,
        input.vers,
        input.path,
      );
    case "packages.npmRange":
      return (await importOriginal("fix/codemods/packages/ranges.js")).npmRange(
        input.original,
        input.vers,
      );
    case "packages.pythonRange":
      return (await importOriginal("fix/codemods/packages/ranges.js")).pythonRange(
        input.original,
        input.vers,
        input.poetry ?? false,
      );
    case "packages.standalone": {
      const mod = await importOriginal("fix/codemods/packages/index.js");
      return mod.standaloneSuccessor(input.rule, input.ecosystem) ?? undefined;
    }
    case "packages.manifestSource":
      return withFiles(input.files, async (root) => {
        const mod = await importOriginal("fix/codemods/packages/index.js");
        return mod.manifestSource(root, input.path);
      });
    case "packages.planManifest":
      return withFiles(input.files, async (root) => {
        const mod = await importOriginal("fix/codemods/packages/index.js");
        const result = resultFor(input.files, root, input);
        const refusals = [];
        const npm = new Map((input.npm ?? []).map((item) => [item.id, { from: item.from, to: item.to }]));
        const patches = await mod.planManifestReplacements(
          result,
          input.npmRules ?? [],
          npm,
          new Set(input.skippedImports ?? []),
          (finding, reason) => refusals.push(compactFinding(finding, reason)),
        );
        return clean({ patches, refusals });
      });
    case "packages.planCoordinates":
      return withFiles(input.files, async (root) => {
        const mod = await importOriginal("fix/codemods/packages/coordinates.js");
        const result = resultFor(input.files, root, input);
        const refusals = [];
        const patches = await mod.planCoordinateReplacements(result, (finding, reason) =>
          refusals.push(compactFinding(finding, reason)),
        );
        return clean({ patches, refusals });
      });
    case "shared.kubernetesApi":
      return (await importOriginal("fix/codemods/shared/kubernetes-schema.js")).structuralApi(
        input.from,
        input.kind,
      );
    case "shared.kubernetes":
      return withFiles({}, async () => {
        const mod = await importOriginal("fix/codemods/shared/kubernetes-schema.js");
        const manifest = mod.readManifest(input.text);
        const result = mod.structuralEdits(manifest, input.line, input.api);
        return Array.isArray(result) ? { edits: result } : { reason: result };
      });
    case "shared.pythonIni": {
      const mod = await importOriginal("fix/codemods/shared/python-ini.js");
      const refusals = [];
      const text = mod.rewritePythonIni(
        input.name,
        input.path,
        input.source,
        input.findings,
        input.supported,
        (finding, reason) => refusals.push(compactFinding(finding, reason)),
      );
      return clean({ text, refusals });
    }
    case "shared.pythonClassifiers": {
      const mod = await importOriginal("fix/codemods/shared/python-classifiers.js");
      const refusals = [];
      const text = mod.rewritePythonClassifiers(
        input.text,
        input.findings,
        (finding, reason) => refusals.push(compactFinding(finding, reason)),
      );
      return clean({ text, refusals });
    }
    case "shared.runnerLabels": {
      const mod = await importOriginal("fix/codemods/shared/runner-labels.js");
      const refusals = [];
      const edits = await mod.planRunnerLabels(input.contents, input.findings, (finding, reason) =>
        refusals.push(compactFinding(finding, reason)),
      );
      return clean({ edits, refusals });
    }
    case "shared.setupRuntime": {
      const mod = await importOriginal("fix/codemods/shared/setup-runtime.js");
      return withFiles(input.files ?? {}, async (root) => {
        const result = resultFor(input.files, root, input);
        const refusals = [];
        const planner = mod.setupRuntimePlanner(result);
        const edits = await planner(input.contents, input.findings, (finding, reason) =>
          refusals.push(compactFinding(finding, reason)),
        );
        return clean({ edits, refusals });
      });
    }
    case "fixer.plan":
      return planFixer(input, importOriginal);
    default:
      throw new Error(`unknown codemod-language op ${input.op}`);
  }
}

export async function run(input, importOriginal) {
  return clean(await op(input, importOriginal));
}
