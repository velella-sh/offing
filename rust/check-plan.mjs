import { readFileSync } from "node:fs";
import path from "node:path";
import { baselineSources, runtimeGraph, sourceProgram, sourceRoot } from "./source-model.mjs";

const plan = readFileSync(path.join(sourceRoot, "rust/PLAN.md"), "utf8");
const packages = plan.split("## Packages\n")[1]?.split("## Deferred runtime imports")[0];
if (!packages) throw new Error("Missing package section in rust/PLAN.md");
const files = baselineSources();
const owner = new Map();
const info = new Map();
const waveSizes = [0, 0, 0, 0];
const backticks = (line) => [...line.matchAll(/`([^`]+)`/g)].map((match) => match[1]);

for (const [, id, body] of packages.matchAll(/^### ([a-z-]+)\n([^]*?)(?=^### |(?![^]))/gm)) {
  const match = /- \*\*Wave\*\* (\d+)\n- \*\*Lines\*\* (\d+)\n- \*\*Owns\*\* ([^]*?)\n- \*\*Needs\*\* ([^\n]+)\n- \*\*Gate\*\* ([^\n]+)/.exec(body);
  if (!match) throw new Error(`Missing plan fields for ${id}`);
  const [, waveText, count, owned, needs] = match;
  const wave = Number(waveText);
  if (wave < 1 || wave > 4 || ++waveSizes[wave - 1] > 8 || info.has(id)) {
    throw new Error(`Invalid or overfilled wave for ${id}`);
  }

  let lines = 0;
  for (const spec of backticks(owned)) {
    const matches = files.filter((file) => spec.endsWith("/") ? file.startsWith(spec) : file === spec);
    if (!matches.length) throw new Error(`Invalid ownership path ${spec}`);
    for (const file of matches) {
      if (owner.has(file)) throw new Error(`Multiple owners for ${file}: ${owner.get(file)}, ${id}`);
      owner.set(file, id);
      if (file.includes("/vendor/") || file.endsWith(".generated.ts")) continue;
      const content = readFileSync(path.join(sourceRoot, file), "utf8");
      lines += content.length ? content.replace(/\r?\n$/, "").split(/\r?\n/).length : 0;
    }
  }
  if (lines < 4000 || lines > 6000 || lines !== Number(count)) throw new Error(`${id} owns ${lines} lines (listed ${count})`);
  info.set(id, { wave, needs: new Set([...needs.matchAll(/\]\(#([a-z-]+)\)/g)].map((match) => match[1])) });
}
for (const file of files) {
  if (!owner.has(file)) throw new Error(`Unowned file: ${file}`);
}
if (waveSizes.some((count) => !count)) throw new Error("Expected four occupied waves");

const listed = new Set();
for (const [, target, waveText, callers] of plan.matchAll(/^\| `(src\/[^\n`]+)` \| (\d+) \| (.*?) \|$/gm)) {
  if (info.get(owner.get(target))?.wave !== Number(waveText)) throw new Error(`Wrong target wave for ${target}`);
  for (const caller of backticks(callers)) {
    const edge = `${caller} -> ${target}`;
    if (listed.has(edge)) throw new Error(`Duplicate deferred import: ${edge}`);
    listed.add(edge);
  }
}

const graph = runtimeGraph(files, sourceProgram(files));
const expected = new Set();
const earlier = new Map([...info.keys()].map((id) => [id, new Set()]));
for (const [file, imports] of Object.entries(graph)) {
  for (const target of imports) {
    if (!target.startsWith("src/")) continue; // External modules and documented tooling boundaries.
    const caller = owner.get(file);
    const callee = owner.get(target);
    if (!callee) throw new Error(`Unmodeled import ${file} -> ${target}`);
    if (caller === callee) continue;
    if (info.get(caller).wave > info.get(callee).wave) earlier.get(caller).add(callee);
    else expected.add(`${file} -> ${target}`);
  }
}
function compare(actual, expected, label) {
  const missing = [...expected].filter((edge) => !actual.has(edge));
  const extra = [...actual].filter((edge) => !expected.has(edge));
  if (missing.length || extra.length) {
    throw new Error(`${label}: missing ${missing.join(", ")}; extra ${extra.join(", ")}`);
  }
}
compare(listed, expected, "Deferred imports");
for (const [id, { needs }] of info) compare(needs, earlier.get(id), `${id} prerequisites`);
console.log(`${files.length} files, ${info.size} packages, waves ${waveSizes.join("/")}, ${listed.size} deferred imports`);
