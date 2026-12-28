import { rmSync } from "node:fs";
import { mkdtemp, rm, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import process from "node:process";

import { CODEOWNERS_LOCATIONS } from "../../codeowners.js";
import { isMissingGit } from "../../fleet/git.js";
import { FleetHostError, type FleetSelection } from "../../fleet/host.js";
import { fetchPublicTree, validRepositoryPath } from "../../fleet/remote.js";

const OWNER_REPOSITORY = /^[A-Za-z0-9][A-Za-z0-9-]*\/[A-Za-z0-9_.-]+$/u;
const SIGNALS = ["SIGINT", "SIGTERM"] as const;

/** True only for the `owner/repo` form with nothing at that local path, which always wins. */
export async function isRemoteRepository(target: string): Promise<boolean> {
  if (!OWNER_REPOSITORY.test(target) || !validRepositoryPath(target)) return false;
  return stat(target).then(
    () => false,
    (error: NodeJS.ErrnoException) => error.code === "ENOENT",
  );
}

/** The files the detectors declare, plus CODEOWNERS for `--by-owner`. The repository's own config is not read. */
async function detectorSelection(): Promise<FleetSelection> {
  const { selection } = await import("../../fleet/index.js");
  const owners = new Set<string>(CODEOWNERS_LOCATIONS);
  return {
    patterns: [...selection.patterns, ...CODEOWNERS_LOCATIONS.map((file) => `/${file}`)],
    includes: (file) => selection.includes(file) || owners.has(file),
  };
}

/** Runs `use` on a temporary sparse copy of a public GitHub repository, then deletes it. */
export async function withRemoteRepository<T>(
  name: string,
  use: (directory: string) => Promise<T>,
  origin?: string,
): Promise<T> {
  const directory = await mkdtemp(join(tmpdir(), "offing-remote-"));
  const interrupted = (signal: NodeJS.Signals) => {
    rmSync(directory, { recursive: true, force: true });
    process.kill(process.pid, signal);
  };
  for (const signal of SIGNALS) process.once(signal, interrupted);
  try {
    await fetchPublicTree(name, directory, await detectorSelection(), origin).catch((error: unknown) => {
      if (isMissingGit(error)) throw new FleetHostError(`Scanning ${name} needs git on PATH.`);
      throw new FleetHostError(
        `No local path ${name}, and github.com/${name} could not be fetched. Check the name; only public repositories work.`,
      );
    });
    return await use(directory);
  } finally {
    for (const signal of SIGNALS) process.removeListener(signal, interrupted);
    await rm(directory, { recursive: true, force: true });
  }
}
