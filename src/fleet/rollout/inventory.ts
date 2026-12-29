import { mkdtemp, readdir, readFile, rm, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { FleetHostError, type FleetHost, type FleetRepository, type FleetSelection } from "../host.js";
import { fleetInputs, fleetSkipReason, type FleetOptions } from "../index.js";
import { validCommit } from "../remote.js";
import {
  type Installation,
  type ResolveWorkflowRef,
  type TopologyIssue,
  type WorkflowLocation,
  type WorkflowTree,
  parseRolloutWorkflow,
  resolveTopology,
  workflowKey,
  workflowPath,
} from "./topology.js";

type Status = "direct" | "shared" | "divergent" | "absent" | "inaccessible" | "unsupported" | "error" | "skipped";
type Issue = TopologyIssue | "invalid-commit" | "snapshot-error";

interface InventoryRow {
  readonly repository: string;
  readonly commit: string | null;
  readonly status: Status;
  readonly skipReason?: string;
  readonly installations: readonly Installation[];
  readonly issues: readonly Issue[];
}

interface SharedTemplate extends WorkflowLocation {
  readonly callers: readonly string[];
}

interface InventoryOptions
  extends Pick<
    FleetOptions,
    "pins" | "jobs" | "include" | "exclude" | "topics" | "repositories" | "includeForks" | "includeArchived"
  > {
  readonly expectedActionPin?: string;
  readonly maxDepth?: number;
}

const selection: FleetSelection = {
  patterns: ["/.github/workflows/*.yml", "/.github/workflows/*.yaml"],
  includes: (path) => workflowPath.test(path),
};
const workflowDirectory = ".github/workflows";
const workflowSizeLimit = 1024 * 1024;
type FleetInput = { readonly repo: FleetRepository; readonly pin: string | undefined };

function missing(error: unknown): boolean {
  return typeof error === "object" && error !== null && "code" in error && error.code === "ENOENT";
}

async function parseTree(directory: string): Promise<WorkflowTree> {
  const files = await readdir(join(directory, workflowDirectory), { withFileTypes: true }).catch((error: unknown) => {
    if (missing(error)) return [];
    throw error;
  });
  const tree = new Map<string, ReturnType<typeof parseRolloutWorkflow>>();
  for (const entry of files.sort((a, b) => a.name.localeCompare(b.name, "en"))) {
    const path = `${workflowDirectory}/${entry.name}`;
    if (!entry.isFile() || !selection.includes(path)) continue;
    const fullPath = join(directory, path);
    const parsed =
      (await stat(fullPath)).size <= workflowSizeLimit ? parseRolloutWorkflow(await readFile(fullPath, "utf8")) : null;
    tree.set(path, parsed);
  }
  return tree;
}

async function fetchTree(host: FleetHost, input: FleetInput, commit: string): Promise<WorkflowTree | undefined> {
  const directory = await mkdtemp(join(tmpdir(), "offing-rollout-"));
  try {
    try {
      await host.fetchFilesAtCommit(input.repo, commit, directory, selection);
    } catch {
      return undefined;
    }
    return await parseTree(directory);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}

function treeReader(host: FleetHost, repos: ReadonlyMap<string, FleetInput>) {
  const cache = new Map<string, Promise<WorkflowTree | undefined>>();
  return ({ repository, commit }: Omit<WorkflowLocation, "path">) => {
    const key = `${repository}@${commit}`;
    const cached = cache.get(key);
    if (cached) return cached;
    const input = repos.get(repository) ?? {
      repo: { name: repository, defaultBranch: null, archived: false, fork: false, disabled: false, topics: [] },
      pin: commit,
    };
    const pending = fetchTree(host, input, commit);
    cache.set(key, pending);
    return pending;
  };
}

function refReader(host: FleetHost): ResolveWorkflowRef | undefined {
  const resolve = host.resolveWorkflowRef?.bind(host);
  if (!resolve) return undefined;
  const cache = new Map<string, Promise<string | undefined>>();
  return (repository, ref) => {
    const key = `${repository}@${ref}`;
    const existing = cache.get(key);
    if (existing) return existing;
    const pending = resolve(repository, ref)
      .then((commit) => (validCommit(commit) ? commit : undefined))
      .catch(() => undefined);
    cache.set(key, pending);
    return pending;
  };
}

function installationStatus(installations: readonly Installation[], expectedPin?: string): Status {
  if (installations.length === 0) return "absent";
  const pins = new Set(installations.map(({ actionPin }) => actionPin));
  if (installations.some(({ movingReference }) => movingReference)) return "divergent";
  if (pins.size > 1 || (expectedPin !== undefined && !pins.has(expectedPin))) return "divergent";
  return installations.some(({ via }) => via.length === 0) ? "direct" : "shared";
}

async function pinnedHead(host: FleetHost, input: FleetInput): Promise<string | null> {
  return input.pin ?? (await host.readDefaultBranchHead(input.repo).catch(() => null));
}

async function inventoryRow(
  host: FleetHost,
  input: FleetInput,
  options: InventoryOptions,
  reader: { readonly read: ReturnType<typeof treeReader>; readonly resolveRef: ResolveWorkflowRef | undefined },
): Promise<InventoryRow> {
  const repository = input.repo.name;
  const empty = { repository, installations: [], issues: [] };
  const skipReason = fleetSkipReason(input.repo, options, input.pin !== undefined);
  if (skipReason) return { ...empty, commit: null, status: "skipped", skipReason };
  const commit = await pinnedHead(host, input);
  if (commit === null) return { ...empty, commit, status: "inaccessible", issues: ["inaccessible"] };
  if (!validCommit(commit)) return { ...empty, commit: null, status: "error", issues: ["invalid-commit"] };
  const root = { repository, commit };
  try {
    const tree = await reader.read(root);
    if (!tree) return { ...empty, commit, status: "inaccessible", issues: ["inaccessible"] };
    const { installations, issues } = await resolveTopology(root, tree, reader, options.maxDepth ?? 9);
    const status = issues.has("inaccessible")
      ? "inaccessible"
      : issues.size > 0
        ? "unsupported"
        : installationStatus(installations, options.expectedActionPin);
    return { repository, commit, status, installations, issues: [...issues].sort() };
  } catch {
    return { ...empty, commit, status: "error", issues: ["snapshot-error"] };
  }
}

function sharedTemplates(rows: readonly InventoryRow[]): SharedTemplate[] {
  const templates = new Map<string, { location: WorkflowLocation; callers: Set<string> }>();
  for (const { repository, installations } of rows) {
    for (const { via, source } of installations) {
      if (via.length === 0) continue;
      for (const location of [...via.slice(1), source]) {
        const key = workflowKey(location);
        const entry = templates.get(key) ?? {
          location: { repository: location.repository, path: location.path, commit: location.commit },
          callers: new Set<string>(),
        };
        entry.callers.add(repository);
        templates.set(key, entry);
      }
    }
  }
  return [...templates]
    .sort(([a], [b]) => a.localeCompare(b, "en"))
    .map(([, { location, callers }]) => ({ ...location, callers: [...callers] }));
}

function coverage(rows: readonly InventoryRow[]) {
  const installed = rows.filter(
    ({ status }) => status === "direct" || status === "shared" || status === "divergent",
  ).length;
  const known = installed + rows.filter(({ status }) => status === "absent").length;
  return { installed, known, unknown: rows.filter(({ status }) => status !== "skipped").length - known };
}

/** Discover workflow topology without running any workflow, Action, or source from a checkout. */
export async function inventoryRollout(host: FleetHost, namespace: string, options: InventoryOptions = {}) {
  const jobs = options.jobs ?? 4;
  if (!Number.isInteger(jobs) || jobs < 1 || jobs > 16) {
    throw new FleetHostError("Fleet concurrency must be an integer between 1 and 16.");
  }
  const unique = new Map<string, FleetInput>();
  for (const { repo, pin } of await fleetInputs(host, namespace, options.pins)) {
    const name = repo.name.toLowerCase();
    if (!unique.has(name)) unique.set(name, { repo: { ...repo, name }, pin });
  }
  const inputs = [...unique.values()].sort((a, b) => a.repo.name.localeCompare(b.repo.name, "en"));
  const remaining = inputs.entries();
  const reader = { read: treeReader(host, unique), resolveRef: refReader(host) };
  const repositories: InventoryRow[] = [];
  await Promise.all(
    Array.from({ length: Math.min(jobs, inputs.length) }, async () => {
      for (const [index, input] of remaining) repositories[index] = await inventoryRow(host, input, options, reader);
    }),
  );
  return { repositories, coverage: coverage(repositories), templates: sharedTemplates(repositories) };
}
