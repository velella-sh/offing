import type { ScanResult } from "../domain.js";
import { omissionNote, selectByExposure } from "../exposure.js";
import { packageGroups } from "../monorepo.js";
import {
  REPORTER_API_VERSION,
  displayLocation,
  describeData,
  escapeMarkdown,
  findingOrder,
  type Reporter,
  type ReporterOptions,
} from "./shared.js";

/** Only trusted web schemes become Markdown links; unsafe or malformed URLs stay plain text. */
function markdownSource(source: { title: string; url: string }): string {
  const title = escapeMarkdown(source.title);
  try {
    const url = new URL(source.url);
    if (url.protocol !== "http:" && url.protocol !== "https:") return title + " (" + escapeMarkdown(source.url) + ")";
    const destination = url.href.replace(
      /[()<>\s]/g,
      (character) => "%" + character.charCodeAt(0).toString(16).toUpperCase().padStart(2, "0"),
    );
    return "[" + title + "](" + destination + ")";
  } catch {
    return title + " (" + escapeMarkdown(source.url) + ")";
  }
}

/** The monorepo's findings by package; nothing outside a monorepo. */
function packageSection(findings: ScanResult["findings"]): string[] {
  const groups = packageGroups(findings);
  if (groups.length === 0) return [];
  const rows = groups.map((group) => {
    const most = Math.max(...group.findings.map((finding) => finding.affectedPackages ?? 0));
    const titles = group.findings.map((finding) => escapeMarkdown(finding.title)).join("<br>");
    return `| ${escapeMarkdown(group.name)} | ${titles} | ${most} |`;
  });
  return ["", "## Packages", "", "| Package | Findings | Affected packages |", "| --- | --- | --- |", ...rows];
}

/**
 * Renders a paste-ready Markdown report with a stable table and evidence links.
 * Findings are in exposure order, with the machine-readable reporters' location/rule order breaking ties.
 * All finding-controlled text is escaped, and only HTTP(S) evidence URLs become links.
 */
export function renderMarkdown(result: ScanResult, options: ReporterOptions = {}): string {
  const { shown: findings, omitted } = selectByExposure([...result.findings].sort(findingOrder), options.showAll);
  const lines = [
    "# Offing scan report",
    "",
    "- **Repository:** " + escapeMarkdown(result.root),
    "- **Scanned:** " + escapeMarkdown(result.scannedAt),
    "- **Findings:** " + findings.length,
    ...(omitted > 0 ? ["- " + escapeMarkdown(omissionNote(omitted) + " Use --show-all to list them.")] : []),
    ...(result.data ? ["- " + escapeMarkdown(describeData(result.data))] : []),
    "",
    "## Findings",
    "",
    "| Severity | Finding | Location | Summary | Replacement | Evidence |",
    "| --- | --- | --- | --- | --- | --- |",
    ...(findings.length === 0
      ? [
          omitted > 0
            ? "| — | Nothing listed | — | Every finding was omitted. | — | — |"
            : "| — | No findings | — | No lifecycle risks found. | — | — |",
        ]
      : findings.map((finding) => {
          const location = displayLocation(finding.location);
          const evidence = finding.sources.length > 0 ? finding.sources.map(markdownSource).join("<br>") : "—";
          return (
            "| " +
            escapeMarkdown(finding.severity) +
            " | " +
            escapeMarkdown(finding.title) +
            " | " +
            escapeMarkdown(location) +
            " | " +
            escapeMarkdown(finding.summary) +
            " | " +
            escapeMarkdown(finding.replacement ?? "—") +
            " | " +
            evidence +
            " |"
          );
        })),
  ];
  lines.push(...packageSection(findings));
  if (result.diagnostics.length > 0) {
    lines.push("", "## Notes", "", ...result.diagnostics.map((diagnostic) => "- " + escapeMarkdown(diagnostic)));
  }
  return lines.join("\n");
}

/** `--format markdown`: paste-ready table with evidence links. */
export const markdownReporter: Reporter = {
  apiVersion: REPORTER_API_VERSION,
  id: "markdown",
  commands: ["scan", "receipt"],
  render: renderMarkdown,
};
