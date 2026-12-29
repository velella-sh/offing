import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ciSnapshotRepository } from "../ci-gate/snapshot.js";
import { exportRef, git } from "../diff.js";
import type { FleetHost, FleetRepository } from "../fleet/host.js";
import { selection } from "../fleet/index.js";
import { validCommit } from "../fleet/remote.js";
import { workflowPath } from "../fleet/rollout/topology.js";

const extra = [
  "CONTRIBUTING.md",
  ".github/CONTRIBUTING.md",
  "docs/CONTRIBUTING.md",
  ".offing-baseline.json",
  ".gitlab-ci.yml",
];
const inputs = {
  patterns: [
    ...selection.patterns,
    "/.github/workflows/*.yml",
    "/.github/workflows/*.yaml",
    ...extra.map((file) => `/${file}`),
  ],
  includes: (file: string) => workflowPath.test(file) || extra.includes(file) || selection.includes(file),
};

export function snapshotHead(root: string): string {
  const base = git(root, ["rev-parse", "--verify", "HEAD^{commit}"], undefined, 4096).toString().trim();
  if (!validCommit(base)) throw new Error("Cannot identify the immutable Git base.");
  return base;
}

export async function withLocalSnapshot<T>(
  root: string,
  base: string,
  use: (directory: string) => Promise<T>,
): Promise<T> {
  const directory = await mkdtemp(join(tmpdir(), "offing-adoption-"));
  try {
    const repository = await ciSnapshotRepository(root, directory);
    const tree = await mkdtemp(join(directory, "tree-"));
    exportRef(repository, base, tree);
    return await use(tree);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}

export async function withRemoteSnapshot<T>(
  host: FleetHost,
  repository: FleetRepository,
  base: string,
  use: (directory: string) => Promise<T>,
): Promise<T> {
  if (!validCommit(base)) throw new Error("A full repository commit SHA is required.");
  const directory = await mkdtemp(join(tmpdir(), "offing-adoption-"));
  try {
    await host.fetchFilesAtCommit(repository, base, directory, inputs);
    return await use(directory);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}
