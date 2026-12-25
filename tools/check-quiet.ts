// `npm run check:quiet`: runs the full `npm run check`, keeps the complete output in a log file, and
// prints only a short summary (or the failing lines) plus the log path. The exit code is the same as
// `npm run check`. The default log lives in the temporary directory so a run adds no untracked file
// to the repository; pass `--log <path>` to keep it somewhere else.

import { spawn } from "node:child_process";
import { mkdir, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

import { npmCli } from "./npm-cli.ts";

export const TIMING_HEADER = "### Check step timing";
export const DEFAULT_LOG_FILE = join(tmpdir(), "offing-check.log");
const MAX_LINE_LENGTH = 300;
const MAX_FAILURE_LINES = 40;
const MAX_SUCCESS_LINES = 30;
const FAILURE_PATTERN =
  /^npm (?:error|ERR!)|\bnot ok\b|✖|AssertionError|\bError:|\berror TS\d+\b|\bexited (?:with )?[1-9]\d*\b|\bfailed\b|\bFAIL\b/i;

export interface CheckQuietOptions {
  logPath: string;
}

/** Parse `--log <path>` or `--log=<path>`; the default is a fixed file in the OS temp directory. */
export function parseArgs(argv: readonly string[], defaultLogPath = DEFAULT_LOG_FILE): CheckQuietOptions {
  let logPath = defaultLogPath;
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (arg === undefined) continue;
    if (arg === "--log") {
      const value = argv[index + 1];
      if (value === undefined || value === "") throw new Error("--log needs a file path");
      logPath = value;
      index += 1;
    } else if (arg.startsWith("--log=")) {
      const value = arg.slice("--log=".length);
      if (value === "") throw new Error("--log needs a file path");
      logPath = value;
    } else {
      throw new Error(`unknown option: ${arg}`);
    }
  }
  return { logPath: resolve(logPath) };
}

function compactLine(line: string): string {
  const trimmed = line.trimEnd();
  return trimmed.length > MAX_LINE_LENGTH ? `${trimmed.slice(0, MAX_LINE_LENGTH - 3)}...` : trimmed;
}

function successSummary(lines: readonly string[]): string[] {
  const start = lines.map((line) => line.trim()).lastIndexOf(TIMING_HEADER);
  if (start >= 0) {
    const table = lines
      .slice(start)
      .map(compactLine)
      .filter((line) => line.trim() !== "");
    return table.slice(-MAX_SUCCESS_LINES);
  }
  return lines
    .map(compactLine)
    .filter((line) => line.trim() !== "")
    .slice(-12);
}

function failureSummary(lines: readonly string[]): string {
  const matches: string[] = [];
  for (const line of lines) {
    if (!FAILURE_PATTERN.test(line)) continue;
    const compact = compactLine(line);
    if (matches.at(-1) !== compact) matches.push(compact);
  }
  if (matches.length === 0) {
    const tail = lines
      .map(compactLine)
      .filter((line) => line.trim() !== "")
      .slice(-20);
    return ["No matching error lines; last lines:", ...tail].join("\n");
  }
  if (matches.length <= MAX_FAILURE_LINES) return matches.join("\n");
  const kept = MAX_FAILURE_LINES - 10;
  const omitted = matches.length - kept - 10;
  return [...matches.slice(0, 10), `... ${omitted} more failure lines in the log ...`, ...matches.slice(-kept)].join(
    "\n",
  );
}

/** Summarize captured `npm run check` output; success shows the step table, failure the error lines. */
export function summarizeOutput(output: string, status: number): string {
  const lines = output.replace(/\r\n?/g, "\n").trimEnd().split("\n");
  if (status === 0) return successSummary(lines).join("\n") || "check passed (no output).";
  return failureSummary(lines);
}

interface CheckRun {
  output: string;
  status: number;
}

function runNpmCheck(): Promise<CheckRun> {
  return new Promise((resolvePromise, reject) => {
    const child = spawn(process.execPath, [npmCli(), "run", "check"], { stdio: ["ignore", "pipe", "pipe"] });
    const chunks: Buffer[] = [];
    child.stdout.on("data", (chunk: Buffer) => chunks.push(chunk));
    child.stderr.on("data", (chunk: Buffer) => chunks.push(chunk));
    child.on("error", reject);
    child.on("close", (code) => {
      resolvePromise({ output: Buffer.concat(chunks).toString("utf8"), status: code ?? 1 });
    });
  });
}

async function main(): Promise<number> {
  const { logPath } = parseArgs(process.argv.slice(2));
  const { output, status } = await runNpmCheck();
  await mkdir(dirname(logPath), { recursive: true });
  await writeFile(logPath, output, "utf8");
  const header = status === 0 ? "check:quiet: passed" : `check:quiet: failed (exit ${status})`;
  process.stdout.write(`${header}\n${summarizeOutput(output, status)}\nFull log: ${logPath}\n`);
  return status;
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  try {
    process.exitCode = await main();
  } catch (error) {
    process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
    process.exitCode = 1;
  }
}
