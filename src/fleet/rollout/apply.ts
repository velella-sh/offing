import { snapshotHead } from "../../adoption-kit/snapshot.js";
import { readAdoptionFile, writeWorkflowEdit } from "../../ci-adoption/files.js";
import {
  digest,
  withJournal,
  writeJournal,
  type ExecutionEntry,
  type ExecutionPlan,
  type Journal,
  type Receipt,
} from "./journal.js";

type Result = { readonly status: "complete" | "stopped"; readonly repository?: string; readonly reason?: string };
type Mode = "apply" | "rollback";

function reason(error: unknown): string {
  return error instanceof Error ? error.message : "Local rollout operation failed.";
}

function authorizedRoot(checkouts: ReadonlyMap<string, string>, entry: ExecutionEntry): string {
  const directory = checkouts.get(entry.repository.toLowerCase());
  if (!directory) throw new Error("No authorized local checkout was supplied.");
  if (snapshotHead(directory) !== entry.base) throw new Error("The authorized checkout base moved.");
  return directory;
}

function receiptFor(entry: ExecutionEntry, journal: Journal, create: boolean): Receipt | undefined {
  const [edit] = entry.proposal.edits;
  if (!edit) throw new Error("An executable proposal must contain a managed workflow change.");
  const expected = {
    repository: entry.repository,
    base: entry.base,
    path: edit.path,
    before: edit.before === null ? null : digest(edit.before),
    after: digest(edit.after),
  };
  const existing = journal.receipts.find(({ repository }) => repository === entry.repository);
  if (existing) {
    if (
      existing.base !== expected.base ||
      existing.path !== expected.path ||
      existing.before !== expected.before ||
      existing.after !== expected.after
    )
      throw new Error("Journal receipt differs from the plan.");
    return existing;
  }
  return create ? { ...expected, state: "pending" } : undefined;
}

function skipChange(mode: Mode, prior: Receipt | undefined, current: string | null, next: string | null): boolean {
  if (mode === "rollback") return !prior || prior.state === "reverted";
  if (prior?.state === "reverted" || prior?.state === "reverting") {
    throw new Error("This journal has begun rollback. Use a new journal for another rollout.");
  }
  if (prior?.state !== "applied") return false;
  if (current !== next) throw new Error("The applied workflow was manually changed.");
  return true;
}

async function changeOne(
  entry: ExecutionEntry,
  directory: string,
  journal: Journal,
  path: string,
  mode: Mode,
): Promise<void> {
  const [edit] = entry.proposal.edits;
  if (!edit) throw new Error("Missing planned workflow edit.");
  const current = await readAdoptionFile(directory, edit.path);
  const prior = receiptFor(entry, journal, false);
  const next = mode === "apply" ? edit.after : edit.before;
  const before = mode === "apply" ? edit.before : edit.after;
  if (skipChange(mode, prior, current, next)) return;
  const receipt = prior ?? receiptFor(entry, journal, true);
  if (!receipt) throw new Error("Missing rollout receipt.");
  if (!prior && current !== before) throw new Error("The workflow differs from the reviewed snapshot.");
  if (current !== before && current !== next) throw new Error("The managed workflow was manually changed.");
  if (!prior) journal.receipts.push(receipt);
  receipt.state = mode === "apply" ? "pending" : "reverting";
  await writeJournal(path, journal);
  if (current !== next) await writeWorkflowEdit(directory, { ...edit, before, after: next });
  receipt.state = mode === "apply" ? "applied" : "reverted";
  await writeJournal(path, journal);
}

function preflight(wave: ExecutionPlan["waves"][number], checkouts: ReadonlyMap<string, string>): Result | undefined {
  for (const entry of wave.repositories) {
    try {
      authorizedRoot(checkouts, entry);
    } catch (error) {
      return { status: "stopped", repository: entry.repository, reason: reason(error) };
    }
  }
  return undefined;
}

async function applyWaves(
  plan: ExecutionPlan,
  checkouts: ReadonlyMap<string, string>,
  journal: Journal,
  path: string,
): Promise<Result> {
  let failures = 0;
  let stopped: Result | undefined;
  for (const wave of plan.waves) {
    const stale = preflight(wave, checkouts);
    if (stale) return stale;
    for (const entry of wave.repositories) {
      try {
        await changeOne(entry, authorizedRoot(checkouts, entry), journal, path, "apply");
      } catch (error) {
        failures++;
        stopped = { status: "stopped", repository: entry.repository, reason: reason(error) };
        if (failures > plan.stop.maxFailures) return stopped;
      }
    }
  }
  return stopped ?? { status: "complete" };
}

async function rollback(
  plan: ExecutionPlan,
  checkouts: ReadonlyMap<string, string>,
  journal: Journal,
  path: string,
): Promise<Result> {
  const entries = plan.waves.flatMap(({ repositories }) => repositories).reverse();
  let stopped: Result | undefined;
  for (const entry of entries) {
    const receipt = receiptFor(entry, journal, false);
    if (!receipt || receipt.state === "reverted") continue;
    try {
      await changeOne(entry, authorizedRoot(checkouts, entry), journal, path, "rollback");
    } catch (error) {
      stopped = { status: "stopped", repository: entry.repository, reason: reason(error) };
    }
  }
  return stopped ?? { status: "complete" };
}

export async function executeRollout(
  plan: ExecutionPlan,
  checkouts: ReadonlyMap<string, string>,
  path: string,
  mode: Mode,
): Promise<Result> {
  return withJournal(path, plan, checkouts, (journal) =>
    mode === "apply" ? applyWaves(plan, checkouts, journal, path) : rollback(plan, checkouts, journal, path),
  );
}
