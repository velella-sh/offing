import type { SessionReport } from "./contracts.js";

export const sessionFormats = ["json", "markdown", "svg"] as const;
export type SessionFormat = (typeof sessionFormats)[number];

const escapeMarkdown = (value: string): string => value.replace(/[\\`*_[\]<>|#]/g, "\\$&");

const entities: Record<string, string> = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&apos;" };
const escapeXml = (value: string): string => value.replace(/[&<>"']/g, (character) => entities[character] ?? "");

const NOTES: Record<SessionReport["status"], string> = {
  "no-events": "No events were recorded for this session.",
  open: "No session end was recorded, so this report may be incomplete.",
  closed: "The session end was recorded.",
};

/** The same labelled numbers in every text format. */
function rows({ counts, checks, coverage }: SessionReport): [string, number][] {
  return [
    ["Recorded preventions", counts.preventions],
    ["Instruction suggestions", counts.suggestions],
    ["Confirmed fixes", counts.confirmedFixes],
    ["Remaining findings", counts.remaining],
    ["Changes passed", checks.passed],
    ["Changes rejected", checks.rejected],
    ["Changes with no data", checks.noData],
    ["Changes unsupported", checks.unsupported],
    ["Changes with errors", checks.error],
    ["Events", coverage.events],
    ["Duplicate events", coverage.duplicates],
    ["Unattributed changes", coverage.unattributed],
    ["Unreadable project records", coverage.malformed],
  ];
}

const ruleLine = (rule: SessionReport["rules"][number]): string =>
  `${rule.ruleId}: ${rule.status}, rejected ${rule.rejections}x${rule.suggested ? ", suggested" : ""}`;

function markdown(report: SessionReport): string {
  return [
    `# Offing session ${escapeMarkdown(report.session)}`,
    "",
    `Status: ${report.status}. ${NOTES[report.status]}`,
    "",
    "| Measure | Count |",
    "| --- | ---: |",
    ...rows(report).map(([label, count]) => `| ${label} | ${count} |`),
    "",
    ...(report.rules.length
      ? ["## Rules", "", ...report.rules.map((rule) => `- ${escapeMarkdown(ruleLine(rule))}`), ""]
      : []),
    `Ebb data: ${escapeMarkdown(report.dataVersions.join(", ") || "none")}`,
  ].join("\n");
}

function svg(report: SessionReport): string {
  const lines = [
    `Offing session ${report.session}`,
    `Status: ${report.status}. ${NOTES[report.status]}`,
    ...rows(report).map(([label, count]) => `${label}: ${count}`),
    ...report.rules.map(ruleLine),
    `Ebb data: ${report.dataVersions.join(", ") || "none"}`,
  ];
  const height = lines.length * 20 + 20;
  return [
    `<svg xmlns="http://www.w3.org/2000/svg" width="640" height="${height}" viewBox="0 0 640 ${height}" role="img" aria-label="${escapeXml(lines.join(". "))}">`,
    '<rect width="100%" height="100%" fill="#fff"/>',
    ...lines.map(
      (line, index) =>
        `<text x="16" y="${index * 20 + 26}" font-family="monospace" font-size="12" fill="#111">${escapeXml(line)}</text>`,
    ),
    "</svg>",
  ].join("");
}

export function renderSessionReport(report: SessionReport, format: SessionFormat): string {
  if (format === "json") return JSON.stringify(report, null, 2);
  return format === "svg" ? svg(report) : markdown(report);
}
