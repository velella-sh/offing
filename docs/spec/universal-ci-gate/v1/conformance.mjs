import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const [binary] = process.argv.slice(2);
if (!binary) throw new Error("Usage: node conformance.mjs /path/to/installed/dist/src/cli.js");
const cli = resolve(binary);
const root = mkdtempSync(join(tmpdir(), "offing-ci-conformance-"));
const git = (...args) => execFileSync("git", args, { cwd: root, encoding: "utf8" }).trim();

function commit(version) {
  writeFileSync(join(root, "package.json"), JSON.stringify({ engines: { node: version } }));
  git("add", "package.json");
  git("-c", "user.name=Offing", "-c", "user.email=offing@example.invalid", "commit", "-qm", version);
  return git("rev-parse", "HEAD");
}

function check(base, head, mode, status, exit) {
  const args = ["scan", ".", "--ci", "--json", "--base", base, "--head", head, "--ci-mode", mode, "--fail-on", "low", "--today", "2026-12-29"];
  const run = spawnSync(process.execPath, [cli, ...args], { cwd: root, encoding: "utf8" });
  assert.equal(run.status, exit, run.stdout + run.stderr);
  const decision = JSON.parse(run.stdout);
  assert.equal(decision.schemaVersion, "offing.ci-decision.v1");
  assert.equal(decision.status, status);
  assert.equal(decision.exitCode, exit);
  if (status === "policy-fail") assert.ok(decision.findings.introduced.length);
  console.log(JSON.stringify({ base, head, mode, status, exit, ebbDataVersion: decision.provenance?.ebbDataVersion }));
}

try {
  git("init", "-q");
  const base = commit("24");
  const head = commit("16");
  check(base, base, "protect", "pass", 0);
  check(base, head, "observe", "report-only", 0);
  check(base, head, "enforce", "policy-fail", 1);
  check("a".repeat(40), head, "protect", "inconclusive", 3);
  check("invalid", head, "protect", "error", 5);
} finally {
  rmSync(root, { force: true, recursive: true });
}
