import { createHash } from "node:crypto";
import { relativePosix } from "../paths.js";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";

import { renderBadgeSvg } from "../badge.js";
import type { Finding, LifecyclePolicy, PolicyRule, ScanResult } from "../domain.js";
import { renderJson, renderSarif } from "../reporters.js";
import { loadConfig } from "../config.js";
import { resolveLifecyclePolicy } from "../fleet-policy/load.js";
import { applyRepositoryPolicy, findingsAtSeverity, lifecycleGateRules, policySuppressedFindings } from "../policy.js";
import { changedLines, planFixSuggestions, selectChangedAnnotations } from "./diff.js";
import { parseAnnotations, parseGate } from "./inputs.js";
import { annotationFor, renderBadge } from "./render.js";
import { selectByExposure } from "../exposure.js";
import { repositoryPredictions } from "../predicted/forecast.js";
import { runReleaseGate } from "./release-gate.js";
import { scanInMode, type ScanOutcome } from "./scan.js";
import type { AnnotationScope, GitHubActionOptions, GitHubActionOutcome, LineRange } from "./types.js";

function scansWholeRepository(options: GitHubActionOptions): boolean {
  return options.mode !== "diff" && !options.sbom && !options.image && !options.paths?.length;
}

function sarifCategory(options: GitHubActionOptions, root: string): string {
  if (options.mode === "diff") return "offing-diff";
  if (options.sbom) return "offing-sbom";
  if (options.image) return "offing-image";
  if (!options.paths?.length) return "offing";
  const paths = [...new Set(options.paths.map((path) => relativePosix(root, resolve(path))))].sort();
  return `offing-paths-${createHash("sha256").update(JSON.stringify(paths)).digest("hex").slice(0, 16)}`;
}

async function writeReports(
  options: GitHubActionOptions,
  result: ScanResult,
  scanned: ScanOutcome,
  policy: LifecyclePolicy | undefined,
  today: string,
  rules: readonly PolicyRule[],
): Promise<{ reportPath: string; sarifPath?: string; sarifUploadPath?: string }> {
  const reportPath = resolve(options.reportPath);
  await mkdir(dirname(reportPath), { recursive: true });
  await writeFile(reportPath, `${renderJson(result)}\n`, "utf8");
  if (!options.sarifPath) return { reportPath };
  const sarifPath = resolve(options.sarifPath);
  await mkdir(dirname(sarifPath), { recursive: true });
  const predictions = scansWholeRepository(options)
    ? await repositoryPredictions(result.root, options.today ?? result.scannedAt.slice(0, 10))
    : undefined;
  const sarifSuppressions = {
    baseline: scanned.suppressed,
    policy: policySuppressedFindings(result.findings, policy, today, rules),
  };
  const sarifOptions = { predictions, sarifCategory: sarifCategory(options, result.root) };
  const sarif = renderSarif(result, { ...sarifOptions, sarifSuppressions });
  await writeFile(sarifPath, `${sarif}\n`, "utf8");
  if (!options.uploadSarif) return { reportPath, sarifPath };

  // GitHub ingests accepted SARIF suppressions as open alerts. Keep the full report and upload active results only.
  const accepted = new Set(sarifSuppressions.policy.map(({ id }) => id));
  const findings = result.findings.filter(({ id }) => !accepted.has(id));
  const sarifUploadPath = `${sarifPath}.github.sarif`;
  await writeFile(sarifUploadPath, `${renderSarif({ ...result, findings }, sarifOptions)}\n`, "utf8");
  return { reportPath, sarifPath, sarifUploadPath };
}

async function writeBadge(
  options: GitHubActionOptions,
  result: ScanResult,
  expiredFailure: boolean,
): Promise<{ badgePath?: string; badgeSvgPath?: string }> {
  if (!options.badgePath) return {};
  const badgePath = resolve(options.badgePath);
  const badgeSvgPath = badgePath.replace(/\.json$/, "") + ".svg";
  await mkdir(dirname(badgePath), { recursive: true });
  await writeFile(badgePath, `${renderBadge(result, expiredFailure)}\n`, "utf8");
  await writeFile(badgeSvgPath, `${renderBadgeSvg(result, expiredFailure)}\n`, "utf8");
  return { badgePath, badgeSvgPath };
}

function selectAnnotations(
  findings: readonly Finding[],
  scope: AnnotationScope,
  changed: ReadonlyMap<string, readonly LineRange[]> | undefined,
): { annotated: readonly Finding[]; unannotated: number } {
  if (scope === "none") return { annotated: [], unannotated: 0 };
  if (scope === "changed" && changed) {
    const selected = selectChangedAnnotations(findings, changed);
    return { annotated: selected.annotated, unannotated: selected.unannotated.length };
  }
  return { annotated: findings, unannotated: 0 };
}

async function planAnnotations(
  root: string,
  options: GitHubActionOptions,
  result: ScanResult,
): Promise<{
  annotations: GitHubActionOutcome["annotations"];
  unannotated: number;
  suggestions: GitHubActionOutcome["suggestions"];
}> {
  if (options.image) return { annotations: [], unannotated: result.findings.length, suggestions: [] };
  const scope = parseAnnotations(options.annotations, options.mode === "diff" ? "diff" : "scan");
  const diffRange = options.mode === "diff" ? options.diffRange : undefined;
  const changed =
    diffRange !== undefined && (scope === "changed" || options.suggestFixes === true)
      ? changedLines(root, diffRange)
      : undefined;
  const selected = selectAnnotations(
    selectByExposure(result.findings, options.showAll === true || options.mode === "diff").shown,
    scope,
    changed,
  );
  const suggestions = options.suggestFixes === true && changed ? await planFixSuggestions(result, changed) : [];
  return { annotations: selected.annotated.map(annotationFor), unannotated: selected.unannotated, suggestions };
}

/** Scans, writes the requested reports, evaluates the gates, and reports whether the job should fail. */
export async function runGitHubAction(options: GitHubActionOptions): Promise<GitHubActionOutcome> {
  const root = resolve(options.root);
  const config = await loadConfig(root);
  const gate = parseGate(options.failOnSeverity, config?.failOn);
  const policy = await resolveLifecyclePolicy({
    root,
    config,
    reference: options.policy,
    requireUnderRoot: true,
    today: options.today ?? new Date().toISOString().slice(0, 10),
  });
  const scanned = await scanInMode(root, options);
  const { expiredFailure, diff, packages, agent } = scanned;
  const today = options.today ?? scanned.result.scannedAt.slice(0, 10);
  const releaseGate = await runReleaseGate(root, options, policy, today);
  const rules = lifecycleGateRules(options.failOnEol ?? false, options.failWithin);
  const result = await applyRepositoryPolicy(
    scanned.result,
    policy,
    today,
    rules,
    scansWholeRepository(options) ? { ignore: config?.ignore } : undefined,
  );
  const reports = await writeReports(options, result, scanned, policy, today, rules);

  const gateFailed = findingsAtSeverity(result.findings, gate).length > 0;
  const policyFailed = (result.policy?.violations.length ?? 0) > 0;
  const badge = await writeBadge(options, result, expiredFailure);
  const planned = await planAnnotations(root, options, result);

  return {
    result,
    ...reports,
    ...(badge.badgePath ? { badgePath: badge.badgePath } : {}),
    ...(badge.badgeSvgPath ? { badgeSvgPath: badge.badgeSvgPath } : {}),
    annotations: planned.annotations,
    unannotated: planned.unannotated,
    suggestions: planned.suggestions,
    failed: expiredFailure || gateFailed || policyFailed || releaseGate?.verdict === "block",
    ...(releaseGate ? { releaseGate } : {}),
    gateFailed,
    gate,
    expiredFailure,
    ...(diff ? { diff } : {}),
    ...(packages ? { packages } : {}),
    ...(agent ? { agent } : {}),
  };
}
