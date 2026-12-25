#!/usr/bin/env node
// Offing Claude Code PreToolUse hook for package installs.
//
// Reads a Bash tool payload on stdin. When the command is an npm, pnpm, yarn, pip, or uv
// install that names packages, each one is checked with `offing guard --protocol` (in parallel).
// An affected package is denied with the reason and replacement. Non-install commands,
// packages with no rule, check failures, and timeouts never block. Set OFFING_SKIP to
// 1 or true to skip the hook.

import { spawn } from "node:child_process";
import { readFileSync, realpathSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

// Keep in sync with package.json; tests/docs-releasing.test.ts fails the release if this drifts.
const PACKAGE_SPEC = "@velella/offing@0.1.5";
/** Per-package check budget. Checks run in parallel so wall time stays under the 60s hook timeout. */
const CHECK_TIMEOUT_MS = 20_000;

/** An Agent Guard v1 answer, plus the dependency it was asked about. */
interface Check {
  decision: "allow" | "warn" | "block";
  reason: string;
  replacement?: string;
  source?: string;
  purl: string;
  version?: string;
}
type CheckResult = { check: Check; error?: never } | { error: string; check?: never };

const NPM_INSTALL = new Set(["install", "i", "add", "in", "ins"]);
const PNPM_INSTALL = new Set(["add", "install", "i"]);
const VALUE_FLAGS = new Set([
  "-w",
  "--workspace",
  "--prefix",
  "--tag",
  "--cache",
  "--loglevel",
  "--registry",
  "--omit",
  "--include",
  "--scope",
  "-r",
  "--requirement",
  "--requirements",
  "-c",
  "--constraint",
  "-i",
  "--index-url",
  "--extra-index-url",
  "-f",
  "--find-links",
  "-t",
  "--target",
  "--python",
  "--python-version",
  "--platform",
  "--implementation",
  "--abi",
  "--root",
  "-C",
  "--config-settings",
  "--with",
  "--directory",
]);

/**
 * Splits a Bash command into top-level segments on `&&`, `||`, `;`, newlines, `|`, and `&`
 * (quotes kept intact). Best-effort: nested shells such as `bash -c "…"` are not inspected.
 */
export function shellSegments(command: string) {
  const segments = [];
  let current = "";
  let quote;
  for (let index = 0; index < command.length; index += 1) {
    const char = command[index];
    if (quote !== undefined) {
      current += char;
      if (char === quote) quote = undefined;
      continue;
    }
    if (char === '"' || char === "'") {
      quote = char;
      current += char;
      continue;
    }
    if (char === "&" || char === "|") {
      if (current.trim()) segments.push(current.trim());
      current = "";
      if (command[index + 1] === char) index += 1;
      continue;
    }
    if (char === ";" || char === "\n") {
      if (current.trim()) segments.push(current.trim());
      current = "";
      continue;
    }
    if (char === "\r") {
      if (current.trim()) segments.push(current.trim());
      current = "";
      if (command[index + 1] === "\n") index += 1;
      continue;
    }
    current += char;
  }
  if (current.trim()) segments.push(current.trim());
  return segments;
}

function tokenize(segment: string) {
  const tokens = [];
  let current = "";
  let quote;
  for (const char of segment) {
    if (quote !== undefined) {
      if (char === quote) quote = undefined;
      else current += char;
      continue;
    }
    if (char === '"' || char === "'") {
      quote = char;
      continue;
    }
    if (/\s/.test(char)) {
      if (current) tokens.push(current);
      current = "";
      continue;
    }
    current += char;
  }
  if (current) tokens.push(current);
  return tokens;
}

function lowerBound(spec: string | undefined) {
  const match = /(\d+)(?:\.(\d+))?(?:\.(\d+))?/.exec(spec ?? "");
  if (!match) return undefined;
  return `${match[1]}.${match[2] ?? "0"}.${match[3] ?? "0"}`;
}

function npmPackage(spec: string) {
  if (!spec || spec.startsWith(".") || spec.startsWith("/") || spec.startsWith("~")) return undefined;
  if (/^[A-Za-z][A-Za-z0-9+.-]*:/.test(spec)) return undefined;
  let name;
  let version;
  if (spec.startsWith("@")) {
    const slash = spec.indexOf("/");
    if (slash <= 1) return undefined;
    const at = spec.indexOf("@", slash + 1);
    name = at === -1 ? spec : spec.slice(0, at);
    version = at === -1 ? undefined : spec.slice(at + 1);
  } else {
    const at = spec.indexOf("@");
    name = at === -1 ? spec : spec.slice(0, at);
    version = at === -1 ? undefined : spec.slice(at + 1);
  }
  if (!/^(?:@[A-Za-z0-9._~-]+\/)?[A-Za-z0-9._~-]+$/.test(name)) return undefined;
  const encoded = name.startsWith("@") ? `%40${name.slice(1)}` : name;
  return { purl: `pkg:npm/${encoded.toLowerCase()}`, version: lowerBound(version), spec };
}

function pypiPackage(spec: string) {
  const match =
    /^\s*([A-Za-z0-9][A-Za-z0-9._-]*)\s*(?:\[[^\]]*\])?\s*(?:(===|==|~=|>=|<=|!=|>|<)\s*([0-9][^\s;#,]*))?/.exec(spec);
  if (!match) return undefined;
  const exact = match[2] === "==" || match[2] === "===" || match[2] === "~=" || match[2] === ">=";
  return {
    purl: `pkg:pypi/${(match[1] ?? "").toLowerCase().replace(/_/g, "-")}`,
    version: exact ? lowerBound(match[3]) : undefined,
    spec,
  };
}

function skipLeading(tokens: string[]) {
  let index = 0;
  while (index < tokens.length && /^[A-Za-z_][\w]*=/.test(tokens[index] ?? "")) index += 1;
  if (tokens[index] === "sudo") index += 1;
  return index;
}

function collectArgs(tokens: string[], start: number) {
  const packages = [];
  let afterTerminator = false;
  for (let index = start; index < tokens.length; index += 1) {
    const argument = tokens[index];
    if (argument === undefined || afterTerminator) continue;
    if (argument === "--") {
      afterTerminator = true;
      continue;
    }
    if (argument.startsWith("-")) {
      if (VALUE_FLAGS.has(argument)) index += 1;
      continue;
    }
    packages.push(argument);
  }
  return packages;
}

/**
 * Registry packages named by one shell segment that is an install command.
 * Returns an empty list for non-install commands and for installs with no package arguments.
 */
export function packagesFromSegment(segment: string) {
  const tokens = tokenize(segment);
  let index = skipLeading(tokens);
  if (index >= tokens.length) return [];

  if (
    (tokens[index] === "python" || tokens[index] === "python3" || tokens[index] === "py") &&
    tokens[index + 1] === "-m" &&
    tokens[index + 2] === "pip"
  ) {
    index += 3;
    if (tokens[index] !== "install") return [];
    return collectArgs(tokens, index + 1).flatMap((spec) => {
      const entry = pypiPackage(spec);
      return entry ? [entry] : [];
    });
  }

  const manager = tokens[index];
  index += 1;
  if (manager === "npm") {
    if (!NPM_INSTALL.has(tokens[index] ?? "")) return [];
    return collectArgs(tokens, index + 1).flatMap((spec) => {
      const entry = npmPackage(spec);
      return entry ? [entry] : [];
    });
  }
  if (manager === "pnpm") {
    if (!PNPM_INSTALL.has(tokens[index] ?? "")) return [];
    return collectArgs(tokens, index + 1).flatMap((spec) => {
      const entry = npmPackage(spec);
      return entry ? [entry] : [];
    });
  }
  if (manager === "yarn") {
    if (tokens[index] === "global") index += 1;
    if (tokens[index] !== "add") return [];
    return collectArgs(tokens, index + 1).flatMap((spec) => {
      const entry = npmPackage(spec);
      return entry ? [entry] : [];
    });
  }
  if (manager === "pip" || manager === "pip3") {
    if (tokens[index] !== "install") return [];
    return collectArgs(tokens, index + 1).flatMap((spec) => {
      const entry = pypiPackage(spec);
      return entry ? [entry] : [];
    });
  }
  if (manager === "uv") {
    if (tokens[index] === "pip" && tokens[index + 1] === "install") {
      return collectArgs(tokens, index + 2).flatMap((spec) => {
        const entry = pypiPackage(spec);
        return entry ? [entry] : [];
      });
    }
    if (tokens[index] === "add") {
      return collectArgs(tokens, index + 1).flatMap((spec) => {
        const entry = pypiPackage(spec);
        return entry ? [entry] : [];
      });
    }
  }
  return [];
}

/** Every registry package an install command in this Bash line would add. */
export function installPackages(command: string) {
  const found = new Map<string, ReturnType<typeof packagesFromSegment>[number]>();
  for (const segment of shellSegments(String(command ?? ""))) {
    for (const entry of packagesFromSegment(segment)) {
      const key = `${entry.purl}@${entry.version ?? ""}`;
      if (!found.has(key)) found.set(key, entry);
    }
  }
  return [...found.values()];
}

function parseCheckCommand(value: string): string[] {
  const trimmed = value.trim();
  if (trimmed.startsWith("[")) {
    try {
      const parsed = JSON.parse(trimmed);
      if (Array.isArray(parsed) && parsed.every((item) => typeof item === "string")) return parsed;
    } catch {
      // Not JSON: split it as words below.
    }
  }
  const words = [];
  let word;
  let quoted = false;
  for (const char of trimmed) {
    if (char === '"') {
      quoted = !quoted;
      word ??= "";
    } else if (!quoted && /\s/.test(char)) {
      if (word !== undefined) words.push(word);
      word = undefined;
    } else {
      word = (word ?? "") + char;
    }
  }
  if (word !== undefined) words.push(word);
  return words;
}

// With the gate at "info", "block" means exactly "a lifecycle rule affects this version".
const GATE = "info";

function guardRequest(purl: string, version?: string) {
  const target = version ? `${purl}@${version}` : purl;
  return JSON.stringify({ schemaVersion: "offing.agent-guard.request.v1", purl: target, context: { failOn: GATE } });
}

function checkCommand() {
  const override = process.env.OFFING_CHECK_COMMAND;
  const words = override ? parseCheckCommand(override) : [];
  if (words.length > 0) return words;
  return ["npx", "--yes", "--package", PACKAGE_SPEC, "offing"];
}

function shellWord(word: string) {
  return process.platform === "win32" && /\s/.test(word) ? `"${word}"` : word;
}

function shouldSkip() {
  const value = process.env.OFFING_SKIP?.trim().toLowerCase();
  return value === "1" || value === "true";
}

/** Runs one `offing guard --protocol`; a request names a single PURL, so callers run these in parallel. */
function runCheck(purl: string, version?: string): Promise<CheckResult> {
  return new Promise((resolve) => {
    const [command = "npx", ...args] = checkCommand().map(shellWord);
    const child = spawn(command, [...args, "guard", "--protocol"], {
      shell: process.platform === "win32",
    });
    let stdout = "";
    let stderr = "";
    let settled = false;
    const finish = (result: CheckResult) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      resolve(result);
    };
    const timer = setTimeout(() => {
      child.kill("SIGKILL");
      finish({ error: "offing guard timed out" });
    }, CHECK_TIMEOUT_MS);
    // A command that exits before reading must not crash the hook; its status is reported below.
    child.stdin?.on("error", () => {});
    child.stdin?.end(guardRequest(purl, version));
    child.stdout?.on("data", (chunk) => {
      stdout += chunk;
    });
    child.stderr?.on("data", (chunk) => {
      stderr += chunk;
    });
    child.on("error", (error) => {
      finish({ error: error.message });
    });
    child.on("close", (status) => {
      if (status !== 0) {
        finish({ error: (stderr || "offing guard failed").trim().split("\n")[0] ?? "offing guard failed" });
        return;
      }
      try {
        finish({ check: { ...JSON.parse(stdout), purl, ...(version ? { version } : {}) } });
      } catch {
        finish({ error: "offing guard returned unreadable output" });
      }
    });
  });
}

export function denialFor(check: Check) {
  const subject = check.version ? `${check.purl}@${check.version}` : check.purl;
  const lines = [`Offing blocked this install: ${subject} — ${check.reason.replace(`; blocking threshold: ${GATE}`, "")}`];
  if (check.replacement) lines.push(`Replacement: ${check.replacement}.`);
  if (check.source) lines.push(`Evidence: ${check.source}`);
  return lines.join("\n");
}

/** Denies a Bash install when any named package is affected; otherwise returns undefined. */
export async function run(
  payload: { tool_name?: string; tool_input?: { command?: string } },
  runner: (purl: string, version?: string) => CheckResult | Promise<CheckResult> = runCheck,
) {
  if (shouldSkip()) return undefined;
  const command = payload?.tool_input?.command;
  if (typeof command !== "string") return undefined;
  if (payload?.tool_name && payload.tool_name !== "Bash") return undefined;

  const packages = installPackages(command);
  const results = await Promise.all(packages.map(({ purl, version }) => Promise.resolve(runner(purl, version))));
  const blockers = [];
  for (const { check, error } of results) {
    if (error || check?.decision !== "block") continue;
    blockers.push(check);
  }
  if (blockers.length === 0) return undefined;

  const reason = blockers.map(denialFor).join("\n\n");
  return {
    systemMessage: `Offing blocked ${blockers.length} deprecated or end-of-life package${blockers.length === 1 ? "" : "s"} before install.`,
    hookSpecificOutput: {
      hookEventName: "PreToolUse",
      permissionDecision: "deny",
      permissionDecisionReason: reason,
    },
  };
}

/** True when this file is the process entry point, even if argv used a symlink (macOS /var vs /private/var). */
export function isEntryPoint(entry = process.argv[1], metaUrl = import.meta.url) {
  if (entry === undefined) return false;
  try {
    return metaUrl === pathToFileURL(realpathSync(resolve(entry))).href;
  } catch {
    return false;
  }
}

if (isEntryPoint()) {
  try {
    const output = await run(JSON.parse(readFileSync(0, "utf8")));
    if (output) process.stdout.write(`${JSON.stringify(output)}\n`);
  } catch {
    // A guardrail must never break the tool call it observes when the payload is unreadable.
  }
}
