import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";
import { baseline, sourceRoot } from "./source-model.mjs";

const [output, extra] = process.argv.slice(2);
if (!output || extra) throw new Error("Usage: node rust/prepare-ebb-replay.mjs <new-output.json>");
const original = path.join(sourceRoot, "rust/.original");
const git = (args) => execFileSync("git", args, { cwd: original, encoding: "utf8" }).trim();
if (git(["rev-parse", "HEAD"]) !== baseline || git(["diff", "--name-only", baseline])) {
  throw new Error("Run node rust/record.mjs build for a clean, locked v0.1.9 oracle");
}
const version = "0.3.4";
const lockfile = JSON.parse(readFileSync(path.join(original, "package-lock.json"), "utf8"));
const ebbRoot = path.join(original, "node_modules/@velella/ebb");
const ebbPackage = JSON.parse(readFileSync(path.join(ebbRoot, "package.json"), "utf8"));
if (lockfile.packages["node_modules/@velella/ebb"].version !== version || ebbPackage.version !== version) {
  throw new Error(`The replay oracle requires Ebb ${version} from its npm lockfile`);
}
const { getActiveDataSync, configureActiveData } = await import(
  pathToFileURL(path.resolve(ebbRoot, ebbPackage.exports["./data"].import))
);
configureActiveData({ pinnedVersion: "bundled" });
const data = getActiveDataSync();
if (data.info.source !== "bundled" || data.info.version !== version) throw new Error("Unexpected Ebb data source");

const files = {};
for (const directory of ["registry", "data"]) {
  const members = readdirSync(path.join(ebbRoot, directory), { recursive: true, withFileTypes: true })
    .filter((member) => member.isFile() && member.name.endsWith(".json"))
    .map((member) => path.relative(ebbRoot, path.join(member.parentPath, member.name)).split(path.sep).join("/"))
    .sort();
  for (const file of members) files[file] = data.readSync(file);
}

writeFileSync(output, JSON.stringify({
  baseline,
  info: data.info,
  registryOwners: JSON.parse(readFileSync(path.join(ebbRoot, "dist/src/public-rule-routes.json"), "utf8")).registryOwners,
  files,
}) + "\n", { flag: "wx" });
