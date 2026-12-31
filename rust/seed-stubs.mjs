// Initial scaffold only. Refuses to replace a file, including a ported module.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import ts from "typescript";
import { baselineSources, sourceRoot } from "./source-model.mjs";
import { renderStubs, rustName } from "./stub-signatures.mjs";

const output = path.join(sourceRoot, "crates/offing/src/port");
const files = baselineSources().filter((file) => file.endsWith(".ts"));
const modules = new Map([["", new Map()]]);
const shared = Object.fromEntries(readFileSync(path.join(sourceRoot, "crates/offing/src/types.rs"), "utf8")
  .matchAll(/^pub (?:struct|enum|type) (\w+)/gm)
  .map(([, name]) => [name, `crate::types::${name}`]));
for (const name of ["DataInfo", "EvidenceSource", "MigrationGuidance", "ReplacementRequirements", "Severity", "SourceLanguage", "UsageMatcher"]) {
  shared[name] = `crate::types::${name}`;
}

for (const file of files) {
  const segments = file.slice("src/".length, -".ts".length).split("/").map(rustName);
  let directory = "";
  for (const segment of segments) {
    const children = modules.get(directory);
    if (!children.has(segment)) children.set(segment, null);
    directory = path.posix.join(directory, segment);
    if (!modules.has(directory)) modules.set(directory, new Map());
  }
  const parent = path.posix.dirname(directory).replace(/^\.$/, "");
  const siblings = modules.get(parent);
  const name = path.posix.basename(directory);
  if (siblings.get(name) !== null) throw new Error(`Rust module name collision at ${file}`);
  siblings.set(name, file);
}

for (const [directory, children] of modules) {
  const parent = path.posix.dirname(directory).replace(/^\.$/, "");
  const file = directory && modules.get(parent).get(path.posix.basename(directory));
  const content = [];
  if (file) {
    const source = ts.createSourceFile(file, readFileSync(path.join(sourceRoot, file), "utf8"), ts.ScriptTarget.Latest, true);
    content.push(`//! Scaffold for \`${file}\`.\n`);
    const stubs = renderStubs(source, shared);
    if (stubs.length) {
      content.push(`const SOURCE: &str = ${JSON.stringify(file)};`);
      content.push(...stubs);
    }
  }
  for (const name of children.keys()) content.push(`${name === path.posix.basename(directory) ? "#[allow(clippy::module_inception)]\n" : ""}pub mod ${name};`);
  if (!content.length) continue;
  const destination = path.join(output, directory || "mod") + ".rs";
  mkdirSync(path.dirname(destination), { recursive: true });
  writeFileSync(destination, content.join("\n\n") + "\n", { flag: "wx" });
}
