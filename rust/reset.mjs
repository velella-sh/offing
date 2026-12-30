// `rust-anything app` runs this in every case folder before the case. Node built-ins and git only, so it also works
// when the TypeScript is gone.
import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// Fixtures are stored with a `.fixture` suffix, so that dependency scanners ignore them; `image` means Dockerfile.
function restoreNames(directory) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) restoreNames(path);
    else if (entry.name.endsWith(".fixture")) {
      const name = entry.name.slice(0, -".fixture".length).split(".");
      renameSync(path, join(directory, name.map((part) => (part === "image" ? "Dockerfile" : part)).join(".")));
    }
  }
}
for (const directory of ["examples", "tests"]) if (existsSync(directory)) restoreNames(directory);
mkdirSync("home", { recursive: true }); // a case may bring files for it

// A Git repository with an end-of-life change on top of a clean commit tagged `clean`. Its Git data stays outside the case
// folder, because index files and object names under `.git` cannot be compared or committed. dump.mjs prints its state.
const date = "2026-12-30T00:00:00Z";
const env = {
  ...process.env,
  GIT_CONFIG_GLOBAL: "/dev/null",
  GIT_CONFIG_NOSYSTEM: "1",
  GIT_AUTHOR_NAME: "Test",
  GIT_AUTHOR_EMAIL: "test@example.com",
  GIT_AUTHOR_DATE: date,
  GIT_COMMITTER_NAME: "Test",
  GIT_COMMITTER_EMAIL: "test@example.com",
  GIT_COMMITTER_DATE: date,
};
const git = (...args) => execFileSync("git", args, { cwd: "repo", env, stdio: "pipe" });
const forecast = "examples/forecast";
mkdirSync("repo");
git("init", "--quiet", "--initial-branch=main", "--separate-git-dir", mkdtempSync(join(tmpdir(), "offing-case-git-")));
git("remote", "add", "origin", "https://github.com/acme/app.git");
const commit = (state, message) => {
  for (const part of ["node", "actions"]) cpSync(join(forecast, `${part}-${state}`), "repo", { recursive: true });
  git("add", "--all");
  git("commit", "--quiet", "--message", message);
};
commit("after", "clean");
git("tag", "clean");
if (existsSync("git-here")) cpSync("repo/.git", ".git");
rmSync("repo/package.json");
commit("before", "old runtimes");
writeFileSync("patch.diff", git("diff", "clean", "HEAD"));

// A Docker archive made from the root file system fixture.
if (existsSync("tests/fixtures/container-rootfs")) {
  const tar = (...args) => execFileSync("tar", args, { stdio: "pipe" });
  mkdirSync("image");
  tar("-cf", "image/layer.tar", "-C", "tests/fixtures/container-rootfs", ".");
  writeFileSync("image/config.json", '{"architecture":"amd64","os":"linux","config":{"Env":["NODE_VERSION=16.20.2"]}}');
  writeFileSync("image/manifest.json", '[{"Config":"config.json","RepoTags":["app:1"],"Layers":["layer.tar"]}]');
  tar("-cf", "image.tar", "-C", "image", ".");
  rmSync("image", { recursive: true });
}
