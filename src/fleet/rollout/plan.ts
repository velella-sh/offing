import { FleetHostError } from "../host.js";
import { validCommit, validRepositoryPath } from "../remote.js";
import type {
  PlannedRepository,
  ProposalRequest,
  ProposeRepository,
  RolloutStopConditions,
  RolloutWave,
  WaveResult,
} from "./contracts.js";
import type { inventoryRollout } from "./inventory.js";
import { workflowPath } from "./topology.js";

type Inventory = Awaited<ReturnType<typeof inventoryRollout>>;
type InventoryRow = Inventory["repositories"][number];

interface PlanOptions extends RolloutStopConditions {
  readonly pilotSize: number;
  readonly waveSize: number;
  readonly template?: ProposalRequest["template"];
}

function validatePlan(options: PlanOptions): void {
  if (
    !Number.isSafeInteger(options.pilotSize) ||
    !Number.isSafeInteger(options.waveSize) ||
    options.pilotSize < 1 ||
    options.waveSize < 1
  ) {
    throw new FleetHostError("Rollout pilot and wave sizes must be positive integers.");
  }
  if (!Number.isSafeInteger(options.maxFailures) || options.maxFailures < 0) {
    throw new FleetHostError("Rollout failure limit must be a non-negative integer.");
  }
  const { template } = options;
  if (
    template &&
    (!validRepositoryPath(template.repository) || !workflowPath.test(template.path) || !validCommit(template.commit))
  ) {
    throw new FleetHostError("Rollout template must name a reusable workflow at an immutable commit.");
  }
}

function requestFor(row: InventoryRow, template?: ProposalRequest["template"]): ProposalRequest | undefined {
  const { status, repository, commit } = row;
  if (!commit || status === "unsupported" || status === "inaccessible" || status === "error" || status === "skipped") {
    return undefined;
  }
  return { repository, base: commit, installation: status, ...(template ? { template } : {}) };
}

async function prepare(request: ProposalRequest, propose: ProposeRepository): Promise<PlannedRepository> {
  const { repository, base, template } = request;
  const proposal = await propose(request).catch(() => ({
    status: "error" as const,
    reason: "Could not produce the repository proposal.",
  }));
  const outcome =
    proposal.status === "ready" && proposal.base !== base
      ? { status: "review" as const, reason: "Proposal base differs from the inventoried commit." }
      : proposal;
  return { repository, base, ...(template ? { template } : {}), proposal: outcome };
}

function groupWaves(ready: readonly PlannedRepository[], { pilotSize, waveSize }: PlanOptions): RolloutWave[] {
  const waves: RolloutWave[] = [];
  for (let offset = 0; offset < ready.length; ) {
    const size = offset === 0 ? pilotSize : waveSize;
    waves.push({ number: waves.length + 1, repositories: ready.slice(offset, offset + size) });
    offset += size;
  }
  return waves;
}

/** Compose independently reviewable pinned proposals and schedule eligible repositories only. */
export async function planRollout(
  inventory: Inventory,
  options: PlanOptions,
  propose: ProposeRepository,
): Promise<{
  proposals: PlannedRepository[];
  unplanned: Inventory["repositories"];
  waves: RolloutWave[];
  stop: RolloutStopConditions;
}> {
  validatePlan(options);
  const proposals: PlannedRepository[] = [];
  const unplanned: InventoryRow[] = [];
  for (const row of inventory.repositories) {
    const request = requestFor(row, options.template);
    if (request) proposals.push(await prepare(request, propose));
    else unplanned.push(row);
  }
  const ready = proposals.filter(({ proposal }) => proposal.status === "ready");
  return {
    proposals,
    unplanned,
    waves: groupWaves(ready, options),
    stop: { maxFailures: options.maxFailures },
  };
}

/** Check bases for the wave about to start, carrying forward prior execution failures. */
export function checkWave(
  wave: RolloutWave,
  heads: ReadonlyMap<string, string>,
  failures: readonly string[],
  { maxFailures }: RolloutStopConditions,
): WaveResult {
  const stale = wave.repositories.filter(({ repository, base }) => heads.get(repository) !== base);
  if (stale.length > 0) {
    return { status: "stopped", reason: "stale-base", repositories: stale.map(({ repository }) => repository) };
  }
  const uniqueFailures = [...new Set(failures)].sort();
  if (uniqueFailures.length > maxFailures) {
    return { status: "stopped", reason: "failure-limit", repositories: uniqueFailures };
  }
  return { status: "ready" };
}
