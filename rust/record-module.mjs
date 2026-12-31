import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";
import { baseline, sourceRoot } from "./source-model.mjs";

const [adapter, input, output, extra] = process.argv.slice(2);
if (!adapter || !input || !output || extra) {
  throw new Error("Usage: node rust/record-module.mjs <trusted-adapter.mjs> <inputs.json> <new-recording.json>");
}
const original = path.join(sourceRoot, "rust/.original");
const git = (args) => execFileSync("git", args, { cwd: original, encoding: "utf8" }).trim();
if (git(["rev-parse", "HEAD"]) !== baseline || git(["diff", "--name-only", baseline])) {
  throw new Error("The oracle must be a clean v0.1.9 checkout from node rust/record.mjs build");
}
const inputs = JSON.parse(readFileSync(input, "utf8"));
if (!Array.isArray(inputs) || inputs.length === 0) throw new Error("The input file must contain at least one case");
const seen = new Set();
for (const test of inputs) {
  if (typeof test?.id !== "string" || !test.id.trim() || seen.has(test.id) || !Object.hasOwn(test, "input")) {
    throw new Error("Each case needs a unique nonempty id and an input");
  }
  seen.add(test.id);
}
const { run } = await import(pathToFileURL(path.resolve(adapter)));
if (typeof run !== "function") throw new Error("The oracle adapter must export run(input, importOriginal)");
async function importOriginal(relative) {
  const resolved = path.resolve(original, "dist/src", relative);
  const local = path.relative(path.join(original, "dist/src"), resolved);
  if (!local || local.startsWith("..") || path.isAbsolute(local) || !local.endsWith(".js")) {
    throw new Error(`Invalid baseline module: ${relative}`);
  }
  return import(pathToFileURL(resolved));
}
function errorOutcome(error) {
  return {
    kind: "error",
    name: typeof error?.name === "string" ? error.name : "Error",
    message: typeof error?.message === "string" ? error.message : String(error),
    ...(typeof error?.code === "string" ? { code: error.code } : {}),
  };
}
async function outcome(input) {
  let answer;
  try {
    answer = await run(input, importOriginal);
  } catch (error) {
    return errorOutcome(error);
  }
  if (answer === undefined) return { kind: "undefined" };
  // Adapters must convert richer objects explicitly. JSON.stringify otherwise drops values silently.
  const value = JSON.parse(JSON.stringify(answer, (_key, value) => {
    if (value === undefined || typeof value === "function" || typeof value === "symbol" ||
        (typeof value === "number" && !Number.isFinite(value))) {
      throw new Error("Oracle adapter returned a value that does not round-trip through JSON");
    }
    return value;
  }));
  return { kind: "value", value };
}
const cases = [];
for (const { id, input } of inputs) cases.push({ id, input, expected: await outcome(structuredClone(input)) });
writeFileSync(output, JSON.stringify({ schema: 1, baseline, cases }, null, 2) + "\n", { flag: "wx" });
