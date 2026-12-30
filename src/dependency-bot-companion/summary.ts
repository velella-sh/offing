import type { inspectUpgradeRefs } from "../upgrade-completeness/render.js";
import type { UpgradeOccurrence } from "../upgrade-completeness/scope.js";
import { companionGroups, type RelatedProposal } from "./groups.js";

type Report = Awaited<ReturnType<typeof inspectUpgradeRefs>>;

const rowLimit = 12;
const detailLimit = 6;
const unsafeControls = /[\p{Cc}\p{Bidi_Control}]/gu;

function safe(value: string): string {
  const clean = value.replace(unsafeControls, " ");
  const clipped = clean.length > 180 ? `${clean.slice(0, 180)}…` : clean;
  return clipped.replace(/[!"#$%&'()*+:;<=>?@[\]\\^`{|}~]/gu, (character) => `&#${character.charCodeAt(0)};`);
}

function bounded<T>(values: readonly T[], format: (value: T) => string): string {
  const text = values.slice(0, detailLimit).map(format).join(", ");
  return values.length > detailLimit ? `${text} (+${values.length - detailLimit} more)` : text;
}

function location({ location: { path, line } }: UpgradeOccurrence): string {
  return `${safe(path)}:${line}`;
}

function mergeNote(merge: Report["merge"]): string {
  if (!merge) return "";
  if (merge.status === "unknown") return `Merge result unknown (${safe(merge.reason)}).`;
  const attribution = merge.attribution === "group" ? "merge-group attribution" : "pull-request attribution";
  const destination = bounded(merge.destinationOnly, location);
  return `Verified result ${safe(merge.refs.result)} (${attribution})${destination ? ` · destination-only: ${destination}` : ""}.`;
}

interface SummaryDetails {
  proposals?: readonly RelatedProposal[];
  exceptions?: readonly UpgradeOccurrence[];
  patch?: string;
}

export function renderCompanion(report: Report, details: SummaryDetails = {}): string {
  const reviewedResult = report.merge?.status === "reviewed" ? report.merge.groups : report.groups;
  const groups = companionGroups(reviewedResult, details.proposals, details.exceptions);
  const header = [
    "### Dependency upgrade verification",
    "",
    mergeNote(report.merge),
    ...(groups.length
      ? ["| Upgrade | Verified occurrences | Paths and evidence |", "| --- | --- | --- |"]
      : ["No comparable upgrade transitions."]),
  ].filter(Boolean);
  for (const { upgrade, paths, overlap, exceptions: excluded } of groups.slice(0, rowLimit)) {
    const { identity, workspace, from, to, updated, total, remaining, unresolved, evidence } = upgrade;
    const unknowns = evidence.filter(({ decision }) => decision.status === "unresolved");
    const details = [
      bounded(paths, safe),
      unknowns.length
        ? `unknown: ${bounded(unknowns, ({ head, decision }) => `${location(head)} (${safe(decision.reason)})`)}`
        : "",
      excluded.length ? `exceptions: ${bounded(excluded, safe)}` : "",
      overlap.length ? `overlap: ${bounded(overlap, (number) => `PR ${number}`)}` : "",
    ]
      .filter(Boolean)
      .join(" · ");
    header.push(
      `| ${safe(identity)} (${safe(workspace)}) ${safe(from)} → ${safe(to)} | ${updated}/${total} updated, ${remaining} remaining, ${unresolved} unknown | ${details} |`,
    );
  }
  if (groups.length > rowLimit) header.push("", `${groups.length - rowLimit} more upgrades omitted.`);
  appendSupplementary(header, report);
  appendVerification(header, report);
  if (details.patch) appendPatch(header, details.patch);
  return `\n\n${header.join("\n")}\n`;
}

function appendSupplementary(lines: string[], report: Report): void {
  if (report.unmatched.length)
    lines.push(
      "",
      `Unmatched evidence: ${bounded(report.unmatched, ({ head, decision }) => `${location(head)} (${safe(decision.reason)})`)}.`,
    );
  if (report.consistency.length)
    lines.push(
      "",
      `Workflow consistency: ${bounded(report.consistency, (item) => `${location(item.occurrence)} (${safe(item.kind)})`)}.`,
    );
  if (report.lockfile.changes.length)
    lines.push(
      "",
      `Lockfile changes: ${bounded(report.lockfile.changes, (item) => `${safe(item.workflow)} (${safe(item.kind)})`)}.`,
    );
}

function appendVerification(lines: string[], { verification }: Report): void {
  if (!verification) return;
  const { migration, support } = verification;
  if (migration.length) {
    lines.push(
      "",
      "Migration verification: " +
        bounded(
          migration.flatMap(({ upgrade, configuration, runs }) => [
            ...configuration.map(
              (item) =>
                safe(upgrade.identity) + " " + safe(item.reason) + " (" + safe(item.path) + ":" + item.line + ")",
            ),
            ...runs.map(
              ({ job, evidence }) =>
                safe(job) + " " + safe(evidence.status === "unknown" ? evidence.reason : evidence.conclusion),
            ),
          ]),
          (item) => item,
        ) +
        ".",
    );
  }
  if (support.length) lines.push("", "Support coverage: " + bounded(support, describeSupport) + ".");
}

function describeSupport(item: NonNullable<Report["verification"]>["support"][number]): string {
  const current = bounded(item.retained, ({ trigger, configuration }) => `(${safe(trigger)} ${safe(configuration)}`);
  const scope = `(${safe(item.workspace)}, ${safe(item.trigger)})`;
  const options = item.reviewOptions.length ? " · restore tests or revise the declared support scope" : "";
  return `${safe(item.runtime)} ${safe(item.version)} ${scope}: ${safe(item.reason)}${current ? " · " + current : ""}${options}`;
}

function appendPatch(lines: string[], patch: string): void {
  if (patch.length > 3000 || /[\p{Cc}\p{Bidi_Control}]/u.test(patch.replaceAll("\n", "").replaceAll("\t", ""))) return;
  const fence = "`".repeat(Math.max(2, ...[...patch.matchAll(/`+/g)].map(([run]) => run.length)) + 1);
  lines.push("", "Verified patch for the pull request head", "", `${fence}diff`, patch.trimEnd(), fence);
}
