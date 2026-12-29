import { effortLines } from "./effort.js";
import type { Plan, PlanItem, PlanUpgrade } from "./plan.js";
import { t } from "./i18n.js";

/** Message when a scan produces no tasks; empty plans still exit zero. */
export const emptyPlanMessage = (): string => t("No migration tasks. The scan found nothing to plan.");

function renderItem(item: PlanItem): string[] {
  const files = item.touches.join(", ");
  const effort = item.effort ? effortLines(item.effort).map((line) => `    ${line}`) : [];
  return [`  ${item.severity.toUpperCase()}  ${item.title}`, `    ${files}`, ...effort];
}

function renderUpgrade(upgrade: PlanUpgrade): string[] {
  const route =
    upgrade.path.length === 0
      ? `    ${t("No route found.")}`
      : `    ${upgrade.complete ? t("Path") : t("Possible path")}: ${[upgrade.current, ...upgrade.path].join(" -> ")}`;
  return [
    `  ${upgrade.runtime} ${upgrade.current} (${upgrade.file}): ${t("support ends {date}", { date: upgrade.deadline })}`,
    upgrade.target === undefined
      ? `    ${t("No target: {reason}", { reason: upgrade.reason ?? "" })}`
      : `    ${t("Target: {target}, supported until {date}", { target: upgrade.target, date: upgrade.supportedUntil ?? "" })}`,
    route,
    ...(upgrade.complete ? [] : [`    ${t("Evidence is incomplete, so this may not be the best route.")}`]),
    ...upgrade.evidence.map((url) => `    ${t("Evidence: {url}", { url })}`),
  ];
}

function planHeading(tasks: number, waves: number): string {
  if (tasks === 1) return waves === 1 ? t("Plan: 1 task in 1 wave") : t("Plan: 1 task in {waves} waves", { waves });
  return waves === 1
    ? t("Plan: {tasks} tasks in 1 wave", { tasks })
    : t("Plan: {tasks} tasks in {waves} waves", { tasks, waves });
}

/**
 * Render a plan as plain text: one section per wave with severity, title, and touched files.
 * When `wave` is set, only that zero-based wave is printed.
 */
export function renderPlanText(plan: Plan, wave?: number): string {
  const upgrades = plan.upgrades ? ["", t("Runtime upgrades"), ...plan.upgrades.flatMap(renderUpgrade)] : [];
  if (plan.summary.items === 0) return [emptyPlanMessage(), ...upgrades].join("\n");

  const waves = wave === undefined ? plan.waves : plan.waves.filter((entry) => entry.index === wave);
  const byId = new Map(plan.items.map((item) => [item.id, item]));
  const lines: string[] = [planHeading(plan.summary.items, plan.summary.waves), ""];

  for (const entry of waves) {
    const items = entry.itemIds.map((id) => byId.get(id)).filter((item): item is PlanItem => item !== undefined);
    lines.push(
      items.length === 1
        ? t("Wave {index} (1 task)", { index: entry.index })
        : t("Wave {index} ({tasks} tasks)", { index: entry.index, tasks: items.length }),
    );
    for (const item of items) lines.push(...renderItem(item));
    lines.push("");
  }

  return [lines.join("\n").trimEnd(), ...upgrades].join("\n");
}
