import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import type { Finding } from "../domain.js";
import { getActiveData } from "../ebb-data.js";

const maxEvents = 128;
const memoryName = "offing-memory-v1";
const idPattern = /^[a-z\d][a-z\d_.-]{0,127}$/iu;
const rulePattern = /^[a-z\d][a-z\d_.-]{0,159}$/iu;

interface Event {
  readonly dataVersion: string;
  readonly rules: readonly string[];
}

function ruleId(value: unknown): value is string {
  return typeof value === "string" && rulePattern.test(value);
}

function parseEvent(value: unknown): Event | undefined {
  if (typeof value !== "object" || value === null || !("dataVersion" in value) || !("rules" in value)) return undefined;
  const { dataVersion, rules } = value;
  if (typeof dataVersion !== "string" || dataVersion.length > 128 || !Array.isArray(rules)) return undefined;
  if (rules.length > 64 || !rules.every(ruleId)) return undefined;
  return { dataVersion, rules };
}

export function validSession(value: unknown): value is string {
  return typeof value === "string" && idPattern.test(value);
}

function hash(value: string): string {
  return createHash("sha256").update(value).digest("hex");
}

function missing(error: unknown): boolean {
  return typeof error === "object" && error !== null && "code" in error && error.code === "ENOENT";
}

async function directory(path: string): Promise<boolean> {
  const stat = await lstat(path).catch((error: unknown) => {
    if (missing(error)) return undefined;
    throw error;
  });
  if (!stat) return false;
  if (!stat.isDirectory()) throw new Error("Agent memory directory must be a regular directory.");
  return true;
}

function location(root: string): string {
  const gitDir = execFileSync("git", ["-C", resolve(root), "rev-parse", "--absolute-git-dir"], {
    cwd: dirname(process.execPath),
    encoding: "utf8",
    timeout: 1000,
    maxBuffer: 65536,
    stdio: ["ignore", "pipe", "ignore"],
    windowsHide: true,
  }).trimEnd();
  return join(gitDir, memoryName);
}

export async function changeMemory(root: string, operation: "enable" | "clear", dryRun: boolean): Promise<string> {
  const path = location(root);
  const exists = await directory(path);
  if (!dryRun && operation === "enable" && !exists) await mkdir(path, { mode: 0o700 });
  if (!dryRun && operation === "clear" && exists) await rm(path, { recursive: true, force: true });
  return dryRun
    ? `Would ${operation} local agent memory.`
    : `Local agent memory: ${operation === "enable" ? "enabled" : "cleared"}.`;
}

function eventIdentity(payload: unknown, env: NodeJS.ProcessEnv) {
  const session =
    typeof payload === "object" && payload !== null && "session_id" in payload ? payload.session_id : undefined;
  const event =
    typeof payload === "object" && payload !== null && "tool_use_id" in payload ? payload.tool_use_id : undefined;
  const id = env.OFFING_SESSION_ID ?? session;
  const eventId = env.OFFING_EVENT_ID ?? event;
  return validSession(id) && validSession(eventId) ? { id, eventId } : undefined;
}

/** Store only rule identifiers and the data version, once per attributed hook event. */
export async function recordMemory(
  root: string,
  payload: unknown,
  env: NodeJS.ProcessEnv,
  findings: readonly Finding[],
): Promise<void> {
  const identity = eventIdentity(payload, env);
  if (!identity) return;
  try {
    const path = location(root);
    if (!(await directory(path))) return;
    const prefix = hash(identity.id);
    const entries = await readdir(path);
    if (entries.length >= maxEvents) return;
    const rules = [...new Set(findings.map(({ ruleId }) => ruleId).filter(ruleId))].sort().slice(0, 64);
    const event: Event = { dataVersion: (await getActiveData()).info.version, rules };
    await writeFile(join(path, `${prefix}-${hash(identity.eventId)}.json`), JSON.stringify(event), {
      flag: "wx",
      mode: 0o600,
    });
  } catch {
    // Opt-in memory cannot affect the hook outcome, including on duplicate delivery.
  }
}

async function readEvent(path: string): Promise<Event | undefined> {
  try {
    const stat = await lstat(path);
    if (!stat.isFile() || stat.size > 16384) return undefined;
    return parseEvent(JSON.parse(await readFile(path, "utf8")));
  } catch {
    return undefined;
  }
}

export async function sessionReport(root: string, session: string) {
  const path = location(root);
  const active = await getActiveData();
  const enabled = await directory(path);
  const files = enabled ? await readdir(path) : [];
  const prefix = `${hash(session)}-`;
  const selected = files
    .filter((file) => file.startsWith(prefix))
    .sort()
    .slice(0, maxEvents);
  const counts = new Map<string, number>();
  let recorded = 0;
  let stale = 0;
  for (const file of selected) {
    const event = await readEvent(join(path, file));
    if (!event || event.dataVersion !== active.info.version) {
      stale++;
      continue;
    }
    recorded++;
    for (const rule of new Set(event.rules)) counts.set(rule, (counts.get(rule) ?? 0) + 1);
  }
  const recurring = [...counts]
    .filter(([, count]) => count > 1)
    .sort(([a], [b]) => a.localeCompare(b, "en"))
    .map(([rule, count]) => ({ rule, count }));
  return {
    schemaVersion: "offing.session-usage.v1",
    enabled,
    complete: false,
    dataVersion: active.info.version,
    recorded,
    stale,
    recurring,
  };
}

export function sessionSummary(report: Awaited<ReturnType<typeof sessionReport>>, markdown = false): string {
  return [
    markdown ? "# Offing session evidence" : "Offing session evidence",
    `Recorded events: ${report.recorded} · excluded stale or unreadable events: ${report.stale}`,
    "Coverage is partial and includes only attributed local hook events.",
    ...report.recurring.map(({ rule, count }) => `- Review recurring lifecycle rule ${rule} (${count} observations)`),
  ].join("\n");
}

export function sessionSvg(report: Awaited<ReturnType<typeof sessionReport>>): string {
  const lines = sessionSummary(report).split("\n");
  const height = 30 + lines.length * 22;
  const labels = lines.map((line, index) => `<text x="16" y="${26 + index * 22}">${line}</text>`);
  return [
    `<svg xmlns="http://www.w3.org/2000/svg" width="950" height="${height}" role="img" aria-label="Offing session evidence">`,
    '<rect width="100%" height="100%" fill="white"/>',
    '<g fill="#202124" font-family="sans-serif" font-size="15">',
    ...labels,
    "</g>",
    "</svg>",
  ].join("\n");
}
