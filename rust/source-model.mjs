import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";
import ts from "typescript";

export const baseline = "52da4272b3bb7ca75d0ce2c981af70c2c40c07d2";
export const sourceRoot = path.resolve(import.meta.dirname, "..");
const git = (args) => execFileSync("git", args, { cwd: sourceRoot, encoding: "utf8", maxBuffer: 16 * 1024 * 1024 });

export function baselineSources() {
  const files = git(["ls-tree", "-rz", "--name-only", baseline, "--", "src"]).split("\0").filter(Boolean);
  files.push("src/commands/index.generated.ts", "src/fix/registry.generated.ts");
  files.sort();
  if (git(["diff", "--name-only", baseline, "--", "src"]).trim()) {
    throw new Error("src/ differs from v0.1.9; run from the frozen source tree");
  }
  return files;
}

export function sourceProgram(files) {
  const config = ts.readConfigFile(path.join(sourceRoot, "tsconfig.base.json"), ts.sys.readFile);
  if (config.error) throw new Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
  const { options } = ts.convertCompilerOptionsFromJson(config.config.compilerOptions, sourceRoot);
  return ts.createProgram(files.filter((file) => file.endsWith(".ts")).map((file) => path.join(sourceRoot, file)), options);
}

export function runtimeGraph(files, program) {
  const known = new Set(files);
  return Object.fromEntries(files.map((file) => {
    const source = program.getSourceFile(path.join(sourceRoot, file));
    const edges = new Set();
    if (!source && file.endsWith(".ts")) throw new Error(`Missing ${file}; run npm run build first`);
    if (source && !source.isDeclarationFile) {
      program.emit(source, (name, code) => {
        if (name.endsWith(".js")) collectImports(file, code, edges, known);
      });
    } else if (file.endsWith(".cjs")) {
      collectImports(file, readFileSync(path.join(sourceRoot, file), "utf8"), edges, known);
    }
    return [file, [...edges].sort()];
  }));
}

function collectImports(file, code, edges, known) {
  function add(specifier) {
    if (!specifier.startsWith(".")) {
      edges.add(specifier);
      return;
    }
    const target = path.posix.normalize(path.posix.join(path.posix.dirname(file), specifier));
    if (target === "src/agent-hooks/bundle.js") {
      edges.add("src/agent-hooks/command.ts"); // tools/bundle-hook.ts bundles this entry point.
      return;
    }
    if (!target.startsWith("src/")) {
      edges.add(target.replace(/\.js$/, ".ts"));
      return;
    }
    const resolved = [target, target.replace(/\.js$/, ".ts")].find((candidate) => known.has(candidate));
    if (!resolved) throw new Error(`${file}: unresolved runtime import ${specifier}`);
    edges.add(resolved);
  }

  function computed(argument) {
    switch (file) {
      case "src/agent-hooks/registry.ts":
        for (const candidate of known) {
          if (/^src\/agent-hooks\/hosts\/[^/]+\.ts$/.test(candidate)) edges.add(candidate);
        }
        break;
      case "src/commands/drivers.ts":
        edges.add("docs/spec/agent-driver/conformance/check.mjs");
        break;
      case "src/upgrade/graph.ts":
        edges.add("@velella/ebb/compat");
        break;
      case "src/usage/tree-sitter.ts":
        add("./vendor/tree-sitter/tree-sitter.cjs");
        break;
      default:
        throw new Error(`${file}: unclassified computed import ${argument?.getText()}`);
    }
  }

  const js = ts.createSourceFile(file + ".js", code, ts.ScriptTarget.Latest, true);
  function visit(node) {
    const declaration = ts.isImportDeclaration(node) || ts.isExportDeclaration(node);
    if (declaration && node.moduleSpecifier) add(node.moduleSpecifier.text);
    if (ts.isCallExpression(node) &&
        (node.expression.kind === ts.SyntaxKind.ImportKeyword ||
         (ts.isIdentifier(node.expression) && ["require", "nodeRequire"].includes(node.expression.text)))) {
      const [argument] = node.arguments;
      if (argument && ts.isStringLiteralLike(argument)) add(argument.text);
      else computed(argument);
    }
    ts.forEachChild(node, visit);
  }
  visit(js);
  if (file === "src/fix/kit/guarded.ts") add("./worker.js"); // A separate Node entry point via execFile.

}
