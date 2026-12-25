#!/usr/bin/env node
// Offing dependency guard for coding-agent hooks.
//
// Reads a hook payload on stdin (an edit or write of a file), finds the dependencies that edit ADDED to a
// manifest or workflow, asks `offing guard --protocol` about each one, and prints a warning that cites the
// evidence. It never blocks and never edits anything: a hook that fails or finds nothing exits 0 quietly.
// The check runs locally against the lifecycle rules bundled with the pinned Offing release.

import { execFileSync, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { basename, isAbsolute, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";

// Replaced with the exact release when the plugin package is generated.
const PACKAGE_SPEC = "__OFFING_PACKAGE__";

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

const NON_DEPENDENCY_KEYS = new Set([
  "name",
  "version",
  "description",
  "main",
  "module",
  "types",
  "type",
  "license",
  "author",
  "homepage",
  "repository",
  "bugs",
  "packageManager",
  "node",
  "npm",
  "engines",
]);

interface Edit {
  old_string?: string;
  new_string?: string;
}
interface Payload {
  cwd?: string;
  tool_name?: string;
  tool_input?: Edit & { command?: string; file_path?: string; edits?: Edit[]; content?: string };
}
interface PatchFile {
  path: string;
  added: string[];
  removed: string[];
  kind: string;
}

function manifestKind(path: string) {
  const name = basename(path);
  if (name === "package.json") return "npm";
  if (/^(requirements|constraints)[\w.-]*\.txt$/i.test(name) || name === "pyproject.toml")
    return name === "pyproject.toml" ? "pyproject" : "requirements";
  if (/(^|\/)\.github\/workflows\/[^/]+\.ya?ml$/i.test(path.replaceAll("\\", "/")) || /^action\.ya?ml$/i.test(name))
    return "workflow";
  return undefined;
}

/** "^2.88.2" -> "2.88.2", ">=1.4" -> "1.4.0", "latest" -> undefined: the lower bound a range names. */
function lowerBound(spec: string | undefined) {
  const match = /(\d+)(?:\.(\d+))?(?:\.(\d+))?/.exec(spec ?? "");
  if (!match) return undefined;
  return `${match[1]}.${match[2] ?? "0"}.${match[3] ?? "0"}`;
}

function npmDependencies(text: string) {
  const found = new Map<string, string | undefined>();
  for (const match of text.matchAll(/"((?:@[a-z0-9][\w.-]*\/)?[a-z0-9][\w.-]*)"\s*:\s*"([^"]*)"/gi)) {
    const [, name = "", spec = ""] = match;
    if (NON_DEPENDENCY_KEYS.has(name)) continue;
    if (!/^[~^<>=*vV]*\s*\d|^latest$|^\*$|^npm:|^workspace:|^x$/.test(spec)) continue;
    const scoped = name.startsWith("@") ? `%40${name.slice(1)}` : name;
    found.set(`pkg:npm/${scoped.toLowerCase()}`, lowerBound(spec));
  }
  return found;
}

const REQUIREMENT =
  /^\s*([A-Za-z0-9][A-Za-z0-9._-]*)\s*(?:\[[^\]]*\])?\s*(?:(===|==|~=|>=|<=|!=|>|<)\s*([0-9][^\s;#,]*))?/;

function requirementDependencies(text: string) {
  const found = new Map<string, string | undefined>();
  for (const line of text.split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("#") || trimmed.startsWith("-") || /^[a-z]+:\/\//i.test(trimmed)) continue;
    const match = REQUIREMENT.exec(trimmed);
    if (!match) continue;
    const exact = match[2] === "==" || match[2] === "===" || match[2] === "~=" || match[2] === ">=";
    found.set(
      `pkg:pypi/${(match[1] ?? "").toLowerCase().replace(/_/g, "-")}`,
      exact ? lowerBound(match[3]) : undefined,
    );
  }
  return found;
}

function pyprojectDependencies(text: string) {
  const found = new Map<string, string | undefined>();
  for (const match of text.matchAll(
    /["']([A-Za-z0-9][A-Za-z0-9._-]*)\s*(?:\[[^\]]*\])?\s*(?:(===|==|~=|>=|<=|!=|>|<)\s*([0-9][^"',;\s]*))?[^"']*["']/g,
  )) {
    const exact = match[2] === "==" || match[2] === "===" || match[2] === "~=" || match[2] === ">=";
    found.set(
      `pkg:pypi/${(match[1] ?? "").toLowerCase().replace(/_/g, "-")}`,
      exact ? lowerBound(match[3]) : undefined,
    );
  }
  return found;
}

function workflowDependencies(text: string) {
  const found = new Map<string, string | undefined>();
  for (const match of text.matchAll(
    /uses:\s*["']?([A-Za-z0-9_.-]+)\/([A-Za-z0-9_.-]+)(?:\/[^@\s"']*)?@(v?\d+(?:\.\d+){0,2})\b/g,
  )) {
    found.set(`pkg:github/${(match[1] ?? "").toLowerCase()}/${(match[2] ?? "").toLowerCase()}`, match[3]);
  }
  return found;
}

/** The dependencies named in a piece of manifest text, as a map of PURL -> version (or undefined). */
export function dependenciesIn(path: string, text: string) {
  switch (manifestKind(path)) {
    case "npm":
      return npmDependencies(text);
    case "requirements":
      return requirementDependencies(text);
    case "pyproject":
      return pyprojectDependencies(text);
    case "workflow":
      return workflowDependencies(text);
    default:
      return new Map<string, string | undefined>();
  }
}

/** Dependencies present after an edit that were not present before it, so unchanged ones are never re-checked. */
export function addedDependencies(path: string, before?: string, after?: string) {
  const previous = dependenciesIn(path, before ?? "");
  const added = [];
  for (const [purl, version] of dependenciesIn(path, after ?? "")) {
    if (!previous.has(purl) || previous.get(purl) !== version) added.push({ purl, version });
  }
  return added;
}

/**
 * Splits a Codex `apply_patch` command into files with the text each one removes and adds. The format is
 * "*** Begin Patch", then "*** Add File: path", "*** Update File: path" (with "@@" hunks of " ", "-" and "+"
 * lines), or "*** Delete File: path", then "*** End Patch".
 */
export function patchFiles(command?: string) {
  const files = [];
  let current: PatchFile | undefined;
  for (const line of String(command ?? "").split(/\r?\n/)) {
    const header = /^\*\*\* (Add|Update|Delete) File: (.+)$/.exec(line);
    if (header?.[1] && header[2]) {
      current = { path: header[2].trim(), removed: [], added: [], kind: header[1] };
      files.push(current);
    } else if (/^\*\*\* (Begin|End) Patch/.test(line) || line.startsWith("*** Move to:") || line.startsWith("@@")) {
      continue;
    } else if (current && current.kind !== "Delete") {
      if (line.startsWith("+")) current.added.push(line.slice(1));
      else if (line.startsWith("-")) current.removed.push(line.slice(1));
    }
  }
  return files.map(({ path, removed, added }) => ({ path, before: removed.join("\n"), after: added.join("\n") }));
}

/** What a hook payload added: the file, and the dependencies its edit introduced. */
export function changesFrom(payload: Payload, readPrevious: (path: string) => string = () => "") {
  const input = payload?.tool_input ?? {};
  if (payload?.tool_name === "apply_patch") {
    const files = patchFiles(input.command);
    return {
      path: files.map((file) => file.path).join(", "),
      added: files.flatMap((file) =>
        manifestKind(file.path) ? addedDependencies(file.path, file.before, file.after) : [],
      ),
    };
  }
  const path = input.file_path;
  if (typeof path !== "string" || !manifestKind(path)) return { path, added: [] };
  switch (payload.tool_name) {
    case "Edit":
      return { path, added: addedDependencies(path, input.old_string, input.new_string) };
    case "MultiEdit":
      return {
        path,
        added: (input.edits ?? []).flatMap((edit) => addedDependencies(path, edit.old_string, edit.new_string)),
      };
    case "Write":
      return { path, added: addedDependencies(path, readPrevious(path), input.content) };
    default:
      return { path, added: [] };
  }
}

/**
 * Splits OFFING_CHECK_COMMAND into argv. It is either a JSON array of strings, or words separated by
 * whitespace, where double quotes keep spaces inside one word (and are removed).
 */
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

/** On Windows the command runs through the shell, which splits an unquoted word at its spaces. */
function shellWord(word: string) {
  return process.platform === "win32" && /\s/.test(word) ? `"${word}"` : word;
}

function runCheck(purl: string, version?: string): CheckResult {
  const [command = "npx", ...args] = checkCommand().map(shellWord);
  const result = spawnSync(command, [...args, "guard", "--protocol"], {
    input: guardRequest(purl, version),
    encoding: "utf8",
    timeout: 45_000,
    shell: process.platform === "win32",
  });
  if (result.status !== 0)
    return {
      error:
        (result.stderr || result.error?.message || "offing guard failed").trim().split("\n")[0] ??
        "offing guard failed",
    };
  try {
    return { check: { ...JSON.parse(result.stdout), purl, ...(version ? { version } : {}) } };
  } catch {
    return { error: "offing guard returned unreadable output" };
  }
}

export function warningFor(check: Check) {
  const subject = check.version ? `${check.purl}@${check.version}` : check.purl;
  const lines = [`Offing: ${subject} — ${check.reason.replace(`; blocking threshold: ${GATE}`, "")}`];
  if (check.replacement) lines.push(`Replacement: ${check.replacement}.`);
  if (check.source) lines.push(`Evidence: ${check.source}`);
  return lines.join("\n");
}

function gitPrevious(cwd: string) {
  return (path: string) => {
    try {
      const relativePath = isAbsolute(path) ? relative(cwd, path) : path;
      return execFileSync("git", ["show", `HEAD:${relativePath.replaceAll("\\", "/")}`], {
        cwd,
        encoding: "utf8",
        stdio: ["ignore", "pipe", "ignore"],
      });
    } catch {
      return "";
    }
  };
}

export function run(payload: Payload, runner = runCheck) {
  const cwd = resolve(payload?.cwd ?? process.cwd());
  const { added } = changesFrom(payload, gitPrevious(cwd));
  const warnings = [];
  const problems = [];
  for (const { purl, version } of added) {
    const { check, error } = runner(purl, version);
    if (error) problems.push(`${purl}: ${error}`);
    else if (check?.decision === "block") warnings.push(warningFor(check));
  }
  if (warnings.length === 0 && problems.length === 0) return undefined;
  const note = problems.length > 0 ? [`Offing could not check: ${problems.join("; ")}.`] : [];
  const body = [...warnings, ...note].join("\n\n");
  return {
    systemMessage:
      warnings.length > 0
        ? `Offing found ${warnings.length} deprecated dependenc${warnings.length === 1 ? "y" : "ies"} in this edit.`
        : "Offing could not check this edit.",
    hookSpecificOutput: {
      hookEventName: "PostToolUse",
      additionalContext: `${body}\n\nTell the user about this and prefer the replacement unless they have a reason to keep the dependency.`,
    },
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const output = run(JSON.parse(readFileSync(0, "utf8")));
    if (output) process.stdout.write(`${JSON.stringify(output)}\n`);
  } catch {
    // A guardrail must never break the edit it observes.
  }
}
