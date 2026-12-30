import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import type { TestContext } from "node:test";

/** A throwaway repository; `commit` writes the files (`null` deletes one) and returns the new SHA. */
export async function temporaryGitRepository(context?: TestContext) {
  const root = await mkdtemp(join(tmpdir(), "offing-incremental-"));
  context?.after(() => rm(root, { recursive: true, force: true }));
  const git = (...args: string[]) =>
    execFileSync(
      "git",
      ["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", ...args],
      {
        cwd: root,
        encoding: "utf8",
      },
    ).trim();
  git("init", "-q", "-b", "main");
  const commit = async (files: Record<string, string | null>) => {
    for (const [path, contents] of Object.entries(files)) {
      if (contents === null) await rm(join(root, path));
      else {
        await mkdir(dirname(join(root, path)), { recursive: true });
        await writeFile(join(root, path), contents);
      }
    }
    git("add", "-A");
    git("commit", "-qm", "change");
    return git("rev-parse", "HEAD");
  };
  return { root, git, commit };
}
