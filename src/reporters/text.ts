import { t } from "../i18n.js";
import { effortLines } from "../effort.js";
import type { DependencyCheck } from "../check-dependency.js";
import { COVERAGE_WALK_LIMIT, type ScanCoverage, type ScanResult } from "../domain.js";
import { omissionNote, selectByExposure } from "../exposure.js";
import { packageGroups } from "../monorepo.js";
import { policyViolationText } from "../policy.js";
import type { MigrationPacket, UpgradePath } from "../migration-packet.js";
import { REPORTER_API_VERSION, displayLocation, compare, describeData, type Reporter } from "./shared.js";

/** How many paths the empty-scan text report lists before saying "... and N more". JSON coverage stays complete. */
export const EMPTY_SCAN_PATH_LIST_LIMIT = 10;

export interface TextOptions {
  /** No Offing config exists yet: lead with a short summary and the next command to run. */
  firstRun?: boolean | undefined;
  /** Also list findings with no source usage. */
  showAll?: boolean | undefined;
  /**
   * What a zero-finding scan checked. When omitted, uses `result.coverage`, then unclassified
   * references on the result (or reports none).
   */
  coverage?: ScanCoverage | undefined;
}

function formatCoverageList(values: readonly string[]): string {
  return values.length === 0 ? t("none") : values.join(", ");
}

/** Path lists in the text report stay short; the JSON `coverage` field keeps every path. */
function formatCoveragePaths(values: readonly string[]): string {
  if (values.length === 0) return t("none");
  if (values.length <= EMPTY_SCAN_PATH_LIST_LIMIT) return values.join(", ");
  const shown = values.slice(0, EMPTY_SCAN_PATH_LIST_LIMIT);
  const more = values.length - EMPTY_SCAN_PATH_LIST_LIMIT;
  return t("{paths}, ... and {count} more", { paths: shown.join(", "), count: more });
}

/** Ecosystems and paths implied by unclassified pins when the scan result has no coverage block. */
export function deriveScanCoverage(result: ScanResult): ScanCoverage {
  const references = result.unclassified?.references ?? [];
  const ecosystems = [...new Set(references.map((reference) => reference.detector))].sort(compare);
  const filesRead = [...new Set(references.map((reference) => reference.location.path))].sort(compare);
  const unsupportedFiles = [...filesRead];
  return { ecosystems, filesRead, unsupportedFiles };
}

function resolveCoverage(result: ScanResult, coverage?: ScanCoverage): ScanCoverage {
  return coverage ?? result.coverage ?? deriveScanCoverage(result);
}

/**
 * The empty-scan footer: what was checked, the data version, and what to try next. Printed only in the
 * text report so machine-readable formats stay focused on findings. Path lists are capped at
 * {@link EMPTY_SCAN_PATH_LIST_LIMIT}; JSON coverage is not.
 */
export function renderEmptyScanHelp(result: ScanResult, coverage?: ScanCoverage): string[] {
  const resolved = resolveCoverage(result, coverage);
  return [
    "",
    t("No lifecycle risks found."),
    t("Ecosystems detected: {list}", { list: formatCoverageList(resolved.ecosystems) }),
    t("Files read: {list}", { list: formatCoveragePaths(resolved.filesRead) }),
    t("Data version: {version}", { version: result.data?.version ?? t("none") }),
    t("Unsupported files: {list}", { list: formatCoveragePaths(resolved.unsupportedFiles) }),
    ...(resolved.truncated
      ? [t("Coverage is partial: only the first {count} entries were checked.", { count: COVERAGE_WALK_LIMIT })]
      : []),
    "",
    t("Next: run `offing scan --demo` to see what a finding looks like."),
    t("Next: after a scan reports findings, run `offing explain <finding-id>` for details."),
  ];
}

/** A headline, the top three findings, and the next command, for a user who has not set Offing up yet. */
export function renderFirstRunSummary(result: ScanResult, showAll?: boolean): string[] {
  const { shown } = selectByExposure(result.findings, showAll);
  const count = shown.length;
  if (result.findings.length === 0) {
    return [
      t("No lifecycle risks found. Offing checked this repository and it looks healthy."),
      t("Next: run `offing init --personal` to check every repository before you push."),
      "",
    ];
  }
  if (count === 0) return [];
  const lines = [
    count === 1
      ? t("Found 1 lifecycle risk. The most urgent:")
      : t("Found {count} lifecycle risks. The most urgent:", { count }),
  ];
  for (const finding of shown.slice(0, 3)) {
    lines.push(`  ${finding.severity.toUpperCase()} ${finding.title} (${displayLocation(finding.location)})`);
  }
  if (count > 3) lines.push(`  ${t("…and {count} more below.", { count: count - 3 })}`);
  lines.push(t("Next: run `offing init --personal` to check every repository before you push."), "");
  return lines;
}

function impactLine(impact: NonNullable<ScanResult["findings"][number]["impact"]>): string {
  return t("Impact: {level} ({usages} usages across {files} files)", {
    level: impact.level,
    usages: impact.usageCount,
    files: impact.affectedFiles,
  });
}

/** One finding's body for the text report; kept separate so `renderText` stays under the complexity ceiling. */
function affectedPackageLines({ affectedPackages, packages }: ScanResult["findings"][number]): string[] {
  if (affectedPackages === undefined) return [];
  const found = packages ? ` (${t("found in {packages}", { packages: packages.join(", ") })})` : "";
  return [t("Affected packages: {count}", { count: affectedPackages }) + found];
}

function packageReportLines(findings: ScanResult["findings"]): string[] {
  return packageGroups(findings).flatMap((group) => [
    "",
    t("Package {name} ({count})", { name: group.name, count: group.findings.length }),
    ...group.findings.map((f) => `  ${f.severity.toUpperCase()} ${f.title} — ${displayLocation(f.location)}`),
  ]);
}

function findingTextLines(finding: ScanResult["findings"][number]): string[] {
  const lines = [
    "",
    `${finding.severity.toUpperCase()} ${finding.title}`,
    `${displayLocation(finding.location)}`,
    t("Confidence: {value}", { value: finding.confidence }),
    finding.summary,
  ];
  if (finding.dependencyPath) lines.push(t("Path: {value}", { value: finding.dependencyPath.join(" > ") }));
  if (finding.replacement) lines.push(t("Replacement: {value}", { value: finding.replacement }));
  if (finding.deadline) lines.push(t("Deadline: {value}", { value: finding.deadline }));
  if (finding.advisoryIds?.length) lines.push(t("Advisories: {value}", { value: finding.advisoryIds.join(", ") }));
  if (finding.impact) {
    lines.push(impactLine(finding.impact));
  }
  if (finding.effort) lines.push(...effortLines(finding.effort));
  lines.push(...affectedPackageLines(finding));
  for (const usage of finding.usages ?? []) {
    const usageLine = usage.location.line ? `:${usage.location.line}` : "";
    lines.push(t("Usage: {value}", { value: `${usage.location.path}${usageLine} — ${usage.kind} ${usage.symbol}` }));
  }
  for (const source of finding.sources) lines.push(t("Source: {url}", { url: source.url }));
  return lines;
}

function policyReportLines(result: ScanResult): string[] {
  return (result.policy?.violations ?? []).flatMap((violation) => ["", policyViolationText(violation)]);
}

function scanSubject(result: ScanResult): string[] {
  if (!result.image) return [t("Repository: {path}", { path: result.root })];
  const { target, components } = result.image;
  const systems = components.filter(({ kind }) => kind !== "package");
  const unknown = components.filter(({ status }) => status === "no-data").length;
  return [
    t("Image: {target}", { target: JSON.stringify(target) }),
    ...systems.map(({ kind, purl, version }) => `${kind === "os" ? "OS" : t("Runtime")}: ${purl}@${version}`),
    t("Components checked: {count} ({unknown} without lifecycle data; use JSON for details)", {
      count: components.length,
      unknown,
    }),
  ];
}

/** The finding count and, when some are left out, why and how to list them. */
function countLines(shown: number, omitted: number): string[] {
  const note = omitted > 0 ? [`${omissionNote(omitted)} ${t("Use --show-all to list them.")}`] : [];
  return [t("Findings: {count}", { count: shown }), ...note];
}

function unclassifiedLines(result: ScanResult): string[] {
  const count = result.unclassified?.count ?? 0;
  if (count === 0) return [];
  return [
    count === 1
      ? t("Unclassified: 1 pinned reference (use JSON output for details)")
      : t("Unclassified: {count} pinned references (use JSON output for details)", { count }),
  ];
}

function baselineLine(state: NonNullable<ScanResult["suppressions"]>): string {
  const expiring =
    state.warnWithinDays === undefined
      ? t("{count} expiring", { count: state.expiring.length })
      : t("{count} expiring within {days} days", { count: state.expiring.length, days: state.warnWithinDays });
  const values = { count: state.suppressed, expiring, expired: state.expired.length };
  return state.suppressed === 1
    ? t("Baseline: 1 finding suppressed, {expiring}, {expired} expired.", values)
    : t("Baseline: {count} findings suppressed, {expiring}, {expired} expired.", values);
}

export function renderText(result: ScanResult, options: TextOptions = {}): string {
  const { shown, omitted } = selectByExposure(result.findings, options.showAll);
  const lines = [
    ...(options.firstRun ? renderFirstRunSummary(result, options.showAll) : []),
    t("Offing scan"),
    ...scanSubject(result),
    ...countLines(shown.length, omitted),
    ...(result.selection?.only?.length ? [t("Only: {list}", { list: result.selection.only.join(", ") })] : []),
    ...(result.selection?.exclude?.length
      ? [t("Excluded: {list}", { list: result.selection.exclude.join(", ") })]
      : []),
    ...(result.data ? [describeData(result.data)] : []),
  ];
  lines.push(...unclassifiedLines(result));

  if (result.findings.length === 0) {
    lines.push(
      ...(result.image
        ? [t("No lifecycle findings for the observed image components.")]
        : renderEmptyScanHelp(result, options.coverage)),
    );
  }

  for (const finding of shown) lines.push(...findingTextLines(finding));
  lines.push(...packageReportLines(shown));

  if (result.suppressions) lines.push("", baselineLine(result.suppressions));

  lines.push(...policyReportLines(result));

  for (const diagnostic of result.diagnostics) {
    lines.push("", t("Note: {text}", { text: diagnostic }));
  }

  return lines.join("\n");
}

/** `--format text`: the default human-readable scan report. */
export const textReporter: Reporter = {
  apiVersion: REPORTER_API_VERSION,
  id: "text",
  commands: ["scan", "check", "check-snippet"],
  render(result, options = {}) {
    return renderText(result, { firstRun: options.firstRun, showAll: options.showAll });
  },
};

export function renderCheckText(check: DependencyCheck): string {
  const lines = [
    t("Offing check"),
    check.version ? `${check.purl}@${check.version}` : check.purl,
    t("Status: {value}", { value: `${check.status}${check.severity ? ` (${check.severity})` : ""}` }),
    ...(check.data ? [describeData(check.data)] : []),
    "",
    check.message,
  ];
  if (check.data?.stale)
    lines.push(
      "",
      t(
        'Warning: The lifecycle data is {days} days old (stale after 30), so this answer may miss recent changes. Run "offing data update".',
        {
          days: check.data.ageDays,
        },
      ),
    );
  for (const finding of check.findings) {
    lines.push("", `${finding.severity.toUpperCase()} ${finding.title}`, finding.summary);
    lines.push(
      t("Event: {value}", { value: finding.event }),
      t("Affected versions: {value}", { value: finding.affectedVersions }),
    );
    if (finding.replacement) lines.push(t("Replacement: {value}", { value: finding.replacement }));
    if (finding.deadline) lines.push(t("Deadline: {value}", { value: finding.deadline }));
    for (const source of finding.sources) lines.push(t("Source: {url}", { url: source.url }));
  }
  return lines.join("\n");
}

export function renderFindingText(finding: ScanResult["findings"][number]): string {
  const lines = [
    `${finding.severity.toUpperCase()} ${finding.title}`,
    t("ID: {value}", { value: finding.id }),
    t("Rule: {value}", { value: finding.ruleId }),
    t("Location: {value}", { value: displayLocation(finding.location) }),
    "",
    finding.summary,
  ];
  if (finding.dependencyPath) lines.push("", t("Path: {value}", { value: finding.dependencyPath.join(" > ") }));
  if (finding.replacement) lines.push("", t("Replacement: {value}", { value: finding.replacement }));
  if (finding.deadline) lines.push(t("Deadline: {value}", { value: finding.deadline }));
  if (finding.advisoryIds?.length) lines.push(t("Advisories: {value}", { value: finding.advisoryIds.join(", ") }));
  if (finding.impact) {
    lines.push(impactLine(finding.impact));
  }
  lines.push(...affectedPackageLines(finding));
  if (finding.usages?.length) {
    lines.push(
      "",
      t("Affected usages:"),
      ...finding.usages.map((usage) => {
        const usageLine = usage.location.line ? `:${usage.location.line}` : "";
        return `- ${usage.location.path}${usageLine} — ${usage.kind} ${usage.symbol}`;
      }),
    );
  }
  lines.push("", t("Sources:"), ...finding.sources.map((source) => `- ${source.title}: ${source.url}`));
  return lines.join("\n");
}

function renderUpgradePath(path: UpgradePath): string[] {
  const target = path.target.replacement
    ? path.target.replacement
    : `${path.target.title} (${path.target.versions}${path.target.endsOn ? `, supported until ${path.target.endsOn}` : ""})`;
  return [
    "Upgrade path:",
    `- From: ${path.from.title} (${path.from.versions})`,
    ...path.skipped.map(
      (line) =>
        `- Skip: ${line.title} (${line.versions}) — ${line.status === "ended" ? "support has ended" : `support ends ${line.endsOn}`}`,
    ),
    `- Land on: ${target}`,
  ];
}

export function renderMigrationPacketText(packet: MigrationPacket): string {
  const lines = [
    `Migration context: ${packet.finding.title}`,
    `Finding: ${packet.finding.id}`,
    `Severity: ${packet.finding.severity}`,
    "",
    "Affected files:",
    ...packet.affectedFiles.map((path) => `- ${path}`),
    "",
    "Constraints:",
    ...packet.constraints.map((constraint) => `- ${constraint}`),
    "",
    "Migration steps:",
    ...packet.steps.map((step, index) => `${index + 1}. ${step.title}: ${step.instructions}`),
    ...(packet.upgradePath ? ["", ...renderUpgradePath(packet.upgradePath)] : []),
    "",
    "Verification:",
    ...packet.verification.map((verification) => `- ${verification.command} — ${verification.purpose}`),
    "",
    "Sources:",
    ...packet.sources.map((source) => `- ${source.title}: ${source.url}`),
  ];
  return lines.join("\n");
}
