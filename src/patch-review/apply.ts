import { execFileSync } from "node:child_process";
import { DiffError, git, stderrMessage } from "../diff.js";
import { PatchReviewError, validatePatch } from "./input.js";

export function patchBase(root: string, base: string): string {
  if (!base || base.startsWith("-")) throw new DiffError("Patch review needs --base <commit>.");
  return git(root, ["rev-parse", "--verify", "--end-of-options", `${base}^{commit}`])
    .toString()
    .trim();
}

/** Use the regular Git path checks and hunk validation. The caller owns an isolated snapshot. */
export function applySnapshotPatch(directory: string, bytes: Buffer): Map<string, string> {
  validatePatch(bytes);
  const env = {
    PATH: process.env.PATH,
    SystemRoot: process.env.SystemRoot,
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_CONFIG_GLOBAL: process.platform === "win32" ? "NUL" : "/dev/null",
    GIT_CEILING_DIRECTORIES: directory,
  };
  const run = (flags: string[]) =>
    execFileSync("git", ["apply", "--whitespace=nowarn", ...flags, "-"], {
      cwd: directory,
      env,
      input: bytes,
      windowsHide: true,
      stdio: ["pipe", "pipe", "pipe"],
    }).toString();
  try {
    const stats = run(["--numstat", "-z"]);
    run(["--check"]);
    run([]);
    return pureRenames(bytes.toString("utf8"), stats);
  } catch (error) {
    throw new PatchReviewError("conflict", stderrMessage(error) ?? "Patch does not apply to the selected base.");
  }
}

function pureRenames(text: string, stats: string): Map<string, string> {
  const paths = new Map<string, string>();
  for (const section of text.split(/^diff --git /m).slice(1)) {
    if (/^@@/m.test(section)) continue;
    const from = /^rename from (.+)$/m.exec(section)?.[1];
    const to = /^rename to (.+)$/m.exec(section)?.[1];
    if (from && to && stats.includes(to)) paths.set(from, to);
  }
  return paths;
}
