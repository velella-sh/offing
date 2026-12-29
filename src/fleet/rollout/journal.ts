import { createHash, randomUUID } from "node:crypto";
import { lstat, open, readFile, rename, rm, writeFile } from "node:fs/promises";
import { z } from "zod/v4";
import { installationPath } from "../../ci-adoption/index.js";
import { intactManagedWorkflow } from "../../ci-adoption/workflow.js";
import { validCommit } from "../remote.js";
import { repositoryKey, rolloutVersion } from "./index.js";

const content = z
  .string()
  .max(1024 * 1024)
  .refine(intactManagedWorkflow);
const edit = z.object({ path: z.literal(installationPath), before: content.nullable(), after: content });
const entry = z.object({
  repository: repositoryKey,
  base: z.string().refine(validCommit),
  proposal: z.object({
    status: z.literal("ready"),
    base: z.string().refine(validCommit),
    edits: z.array(edit).length(1),
  }),
});
const rollout = z.object({
  schemaVersion: z.literal(rolloutVersion),
  stop: z.object({ maxFailures: z.number().int().nonnegative() }),
  waves: z.array(z.object({ number: z.number().int().positive(), repositories: z.array(entry).min(1) })),
});
const journal = z.object({
  version: z.literal(1),
  binding: z.string(),
  receipts: z.array(
    z.object({
      repository: repositoryKey,
      base: z.string(),
      path: z.literal(installationPath),
      before: z.string().nullable(),
      after: z.string(),
      state: z.enum(["pending", "applied", "reverting", "reverted"]),
    }),
  ),
});

export type ExecutionPlan = z.infer<typeof rollout>;
export type ExecutionEntry = z.infer<typeof entry>;
export type Journal = z.infer<typeof journal>;
export type Receipt = Journal["receipts"][number];

export function executionPlan(input: unknown): ExecutionPlan {
  const plan = rollout.parse(input);
  const repositories = new Set<string>();
  for (const [index, wave] of plan.waves.entries()) {
    if (wave.number !== index + 1) throw new Error("Rollout waves are out of sequence.");
    for (const { repository, base, proposal } of wave.repositories) {
      if (repositories.has(repository.toLowerCase()) || proposal.base !== base)
        throw new Error("Rollout has an inconsistent repository base.");
      repositories.add(repository.toLowerCase());
    }
  }
  return plan;
}

export function digest(contents: string): string {
  return createHash("sha256").update(contents).digest("hex");
}

export async function writeJournal(path: string, value: Journal): Promise<void> {
  const temporary = `${path}.${randomUUID()}.tmp`;
  try {
    await writeFile(temporary, `${JSON.stringify(value, null, 2)}\n`, { flag: "wx", mode: 0o600 });
    await rename(temporary, path);
  } finally {
    await rm(temporary, { force: true });
  }
}

async function readJournal(path: string, binding: string): Promise<Journal> {
  const info = await lstat(path).catch((error: NodeJS.ErrnoException) => {
    if (error.code === "ENOENT") return undefined;
    throw error;
  });
  if (!info) return { version: 1, binding, receipts: [] };
  if (!info.isFile() || info.size > 16 * 1024 * 1024) throw new Error("Expected a regular rollout journal.");
  const source: unknown = JSON.parse(await readFile(path, "utf8"));
  const value = journal.parse(source);
  if (value.binding !== binding) throw new Error("This journal belongs to a different plan or checkout map.");
  return value;
}

export async function withJournal<T>(
  path: string,
  plan: ExecutionPlan,
  checkouts: ReadonlyMap<string, string>,
  operate: (value: Journal) => Promise<T>,
): Promise<T> {
  const binding = digest(JSON.stringify([plan, [...checkouts].sort()]));
  const lockPath = `${path}.lock`;
  const lock = await open(lockPath, "wx", 0o600);
  try {
    await lock.writeFile(`${process.pid}\n`);
    return await operate(await readJournal(path, binding));
  } finally {
    await lock.close();
    await rm(lockPath, { force: true });
  }
}
