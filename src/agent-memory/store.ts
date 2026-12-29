import { existsSync, realpathSync } from "node:fs";
import { link, mkdir, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { randomUUID } from "node:crypto";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";

import { defaultCacheDirectory } from "../cache-paths.js";
import { digest, isAgentEvent, type AgentEvent } from "./events.js";

/** The most events one project keeps; each is bounded by the schema, so this also bounds the size on disk. */
export const MAX_EVENTS = 1000;
export const DEFAULT_RETENTION_DAYS = 30;
const MAX_EVENT_BYTES = 4096;

export interface StoreOptions {
  readonly env?: NodeJS.ProcessEnv;
  readonly now?: Date;
}

/** The repository root holding `path`, so a hook running in a subfolder reaches the same project. */
function projectRoot(path: string): string {
  const start = realpathSync(resolve(path));
  for (let directory = start; ; directory = dirname(directory)) {
    // A dotfiles repository in the home folder must not merge every project under it into one.
    if (directory !== homedir() && existsSync(join(directory, ".git"))) return directory;
    if (dirname(directory) === directory) return start;
  }
}

export const projectId = (root: string): string => digest(projectRoot(root));

/**
 * One project's memory, in the user's own cache directory and never inside the repository: repository contents
 * are untrusted, so a clone can neither opt its reader in nor plant records.
 */
export function memoryDirectory(root: string, env: NodeJS.ProcessEnv = process.env): string {
  return join(defaultCacheDirectory(env), "agent-memory", projectId(root));
}

const marker = (directory: string): string => join(directory, "enabled");

export async function isMemoryEnabled(root: string, env: NodeJS.ProcessEnv = process.env): Promise<boolean> {
  return stat(marker(memoryDirectory(root, env))).then(
    () => true,
    () => false,
  );
}

export async function enableMemory(root: string, env: NodeJS.ProcessEnv = process.env): Promise<string> {
  const directory = memoryDirectory(root, env);
  await mkdir(join(directory, "events"), { recursive: true, mode: 0o700 });
  await writeFile(marker(directory), "", { mode: 0o600 });
  return directory;
}

/** Removes this project's records and its opt-in; other projects are untouched. */
export async function clearMemory(root: string, env: NodeJS.ProcessEnv = process.env): Promise<boolean> {
  const directory = memoryDirectory(root, env);
  const existed = existsSync(directory);
  await rm(directory, { recursive: true, force: true });
  return existed;
}

interface Stored {
  file: string;
  event: AgentEvent;
}

function parseEvent(text: string): AgentEvent | undefined {
  try {
    const value: unknown = JSON.parse(text);
    return isAgentEvent(value) ? value : undefined;
  } catch {
    return undefined;
  }
}

export function retentionMs(env: NodeJS.ProcessEnv): number {
  const days = Number(env.OFFING_AGENT_MEMORY_DAYS);
  return (days > 0 ? days : DEFAULT_RETENTION_DAYS) * 86_400_000;
}

/** Reads the live events and deletes the expired ones; unreadable files are counted, not repaired. */
async function load(directory: string, options: StoreOptions): Promise<{ stored: Stored[]; malformed: number }> {
  const events = join(directory, "events");
  const oldest = (options.now ?? new Date()).getTime() - retentionMs(options.env ?? process.env);
  const names = await readdir(events).catch((error: NodeJS.ErrnoException) => {
    if (error.code === "ENOENT") return [];
    throw error;
  });
  const stored: Stored[] = [];
  let malformed = 0;
  for (const name of names.filter((entry) => entry.endsWith(".json")).sort()) {
    const file = join(events, name);
    const text = await readFile(file, "utf8").catch(() => undefined);
    if (text === undefined) continue;
    const event = text.length > MAX_EVENT_BYTES ? undefined : parseEvent(text);
    if (!event || event.projectId !== directory.slice(-64)) malformed += 1;
    else if (Date.parse(event.at) < oldest) await rm(file, { force: true });
    else stored.push({ file, event });
  }
  return { stored, malformed };
}

/** Drops the oldest events past the limit, keeping rejections longest. */
async function prune(directory: string, options: StoreOptions): Promise<void> {
  if ((await readdir(join(directory, "events"))).length <= MAX_EVENTS) return;
  const { stored } = await load(directory, options);
  const weight = ({ event }: Stored): number => (event.outcome === "rejected" ? 1 : 0);
  stored.sort((a, b) => weight(b) - weight(a) || b.event.at.localeCompare(a.event.at));
  await Promise.all(stored.slice(MAX_EVENTS).map(({ file }) => rm(file, { force: true })));
}

/**
 * Adds one event to an opted-in project. A replayed event ID keeps its first record. Each event is its own file,
 * linked into place, so concurrent writers never lose or half-write one another's.
 */
export async function appendEvent(
  root: string,
  event: AgentEvent,
  options: StoreOptions = {},
): Promise<"added" | "duplicate" | "disabled" | "invalid"> {
  const env = options.env ?? process.env;
  if (!(await isMemoryEnabled(root, env))) return "disabled";
  if (!isAgentEvent(event) || event.projectId !== projectId(root)) return "invalid";
  const directory = memoryDirectory(root, env);
  const file = join(directory, "events", `${digest(event.eventId)}.json`);
  const temporary = `${file}.${randomUUID()}.tmp`;
  await writeFile(temporary, `${JSON.stringify(event)}\n`, { flag: "wx", mode: 0o600 });
  try {
    await link(temporary, file);
  } catch (error) {
    if (!(error instanceof Error && "code" in error && error.code === "EEXIST")) throw error;
    return "duplicate";
  } finally {
    await rm(temporary, { force: true });
  }
  await prune(directory, options);
  return "added";
}

/** The read interface for suggestions and session reports: this project's live events, oldest first. */
export async function readEvents(
  root: string,
  options: StoreOptions = {},
): Promise<{ events: AgentEvent[]; malformed: number }> {
  const { stored, malformed } = await load(memoryDirectory(root, options.env ?? process.env), options);
  const events = stored.map(({ event }) => event);
  events.sort((a, b) => a.at.localeCompare(b.at) || a.eventId.localeCompare(b.eventId));
  return { events, malformed };
}
