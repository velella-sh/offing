// Prints the Git state a case left behind, then removes the Git data that reset.mjs put outside the case folder.
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";

const git = (...args) => spawnSync("git", ["-C", "repo", ...args], { encoding: "utf8" }).stdout;
const directory = git("rev-parse", "--absolute-git-dir").trim();
console.log(`HEAD ${git("rev-parse", "--abbrev-ref", "HEAD").trim()}`);
process.stdout.write(git("for-each-ref", "--format=%(refname) %(objectname)"));
process.stdout.write(git("status", "--porcelain", "--untracked-files=all"));
const hooks = join(directory, "hooks");
for (const name of existsSync(hooks) ? readdirSync(hooks).filter((file) => !file.endsWith(".sample")) : []) {
  console.log(`hook ${name}\n${readFileSync(join(hooks, name), "utf8")}`);
}
if (directory.includes("offing-case-git-")) rmSync(directory, { recursive: true, force: true });
