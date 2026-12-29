import { cp, realpath } from "node:fs/promises";
import { z } from "zod/v4";
import { buildAdoptionProposal } from "../../adoption-kit/index.js";
import { snapshotHead, withLocalSnapshot, withRemoteSnapshot } from "../../adoption-kit/snapshot.js";
import { git } from "../../diff.js";
import type { FleetHost, FleetRepository } from "../host.js";
import { validRepositoryPath } from "../remote.js";
import type { ProposeRepository } from "./contracts.js";
import { inventoryRollout } from "./inventory.js";
import { planRollout } from "./plan.js";
import { assertPinnedTemplate, centralTemplateDraft } from "./template.js";

export const rolloutVersion = "offing.adoption-plan.v1";
export const repositoryKey = z.string().refine((name) => validRepositoryPath(name) && name.split("/").length === 2);
const checkoutMap = z.record(repositoryKey, z.string().min(1));

export async function resolveCheckouts(source: unknown): Promise<ReadonlyMap<string, string>> {
  const validated = checkoutMap.parse(source);
  const local = new Map<string, string>();
  const paths = new Set<string>();
  for (const [repository, path] of Object.entries(validated)) {
    const directory = await realpath(path);
    const top = git(directory, ["rev-parse", "--show-toplevel"], undefined, 65536).toString().trimEnd();
    const name = repository.toLowerCase();
    if ((await realpath(top)) !== directory || local.has(name) || paths.has(directory)) {
      throw new Error("Checkout map must name distinct Git repository roots.");
    }
    paths.add(directory);
    local.set(name, directory);
  }
  return local;
}

function repository(name: string): FleetRepository {
  return { name, defaultBranch: "HEAD", archived: false, fork: false, disabled: false, topics: [] };
}

function rootFor(checkouts: ReadonlyMap<string, string>, name: string): string {
  const root = checkouts.get(name);
  if (!root) throw new Error("No local checkout was supplied for this repository.");
  return root;
}

/** Reads Git objects from explicitly named local worktrees without using their working files. */
export function localRolloutHost(checkouts: ReadonlyMap<string, string>): FleetHost {
  return {
    origin: "local",
    listRepositories(namespace) {
      return Promise.resolve(
        [...checkouts.keys()].filter((name) => name.startsWith(`${namespace.toLowerCase()}/`)).map(repository),
      );
    },
    readDefaultBranchHead({ name }) {
      return Promise.resolve().then(() => snapshotHead(rootFor(checkouts, name)));
    },
    async fetchFilesAtCommit({ name }, commit, directory) {
      await withLocalSnapshot(rootFor(checkouts, name), commit, (tree) => cp(tree, directory, { recursive: true }));
      return 0;
    },
  };
}

function proposalAdapter(host: FleetHost): ProposeRepository {
  return async ({ repository: name, base, installation, template }) => {
    const repo = repository(name);
    return withRemoteSnapshot(host, repo, base, async (root) => {
      const proposal = await buildAdoptionProposal(root, base, {
        installation: installation === "divergent" ? "unknown" : installation,
        ...(template ? { template } : {}),
      });
      return proposal.decision;
    });
  };
}

export async function adoptionPlan(
  host: FleetHost,
  namespace: string,
  selection: NonNullable<Parameters<typeof inventoryRollout>[2]>,
  options: Parameters<typeof planRollout>[1],
): Promise<
  {
    schemaVersion: typeof rolloutVersion;
    inventory: Awaited<ReturnType<typeof inventoryRollout>>;
    centralTemplate: Awaited<ReturnType<typeof centralTemplateDraft>>;
  } & Awaited<ReturnType<typeof planRollout>>
> {
  if (options.template) await assertPinnedTemplate(host, options.template);
  const inventory = await inventoryRollout(host, namespace, selection);
  const plan = await planRollout(inventory, options, proposalAdapter(host));
  return { schemaVersion: rolloutVersion, inventory, centralTemplate: await centralTemplateDraft(), ...plan };
}
