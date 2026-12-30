import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { TestContext } from "node:test";

export function fixtureGit(root: string, ...args: string[]): string {
  return execFileSync(
    "git",
    ["-c", "user.name=Offing Fixture", "-c", "user.email=fixture@example.test", "-c", "commit.gpgsign=false", ...args],
    { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] },
  ).trim();
}

export async function fixtureRoot(t: TestContext): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-upgrades-"));
  t.after(() => rm(root, { force: true, recursive: true }));
  await mkdir(join(root, ".github/workflows"), { recursive: true });
  fixtureGit(root, "init", "-q", "--template=", "-b", "destination");
  return root;
}

export function fixtureCommit(root: string, name: string): string {
  fixtureGit(root, "add", "-A");
  fixtureGit(root, "commit", "-qm", name);
  return fixtureGit(root, "rev-parse", "HEAD");
}

export async function writeWorkflow(root: string, name: string, ref: string, exception = "") {
  await writeFile(
    join(root, ".github/workflows", name + ".yml"),
    `name: Test\non: push\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/setup-node@${ref}${exception}\n`,
  );
}
