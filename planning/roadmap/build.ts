// Builds the roadmap issue set, validates it, and writes a local preview.
// Usage: node planning/roadmap/build.ts
// Output: planning/roadmap/out/{issues.json,labels.json,preview.md}

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { ECOSYSTEMS, ecosystemEpic, ecosystemTasks } from "./ecosystems.ts";
import { EXISTING_LABELS, LABELS, LANES, MILESTONE, MONTHS, SIZES, ecosystemLabel, phaseDescription } from "./labels.ts";
import { reassign } from "./reorg.ts";
import { EPICS, TASKS } from "./workstreams.ts";
import { TASKS_REORG } from "./workstreams-reorg.ts";
import { EPICS_CODE, TASKS_CODE } from "./workstreams-code.ts";
import { EPICS_AGENT, TASKS_AGENT } from "./workstreams-agent.ts";
import { EPICS_V08, TASKS_V08 } from "./workstreams-v08.ts";
import type { Item, Epic, Task } from "./types.ts";
import type { Lane, Size } from "./labels.ts";

const here = dirname(fileURLToPath(import.meta.url));
const outDir = join(here, "out");

// Open issues on GitHub at planning time; every one must be mapped.
const OPEN_ISSUES = [15, 16, 17, 30, 31, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62];

const epics = reassign<Epic>([...EPICS, ...ECOSYSTEMS.map(ecosystemEpic), ...EPICS_V08, ...EPICS_CODE, ...EPICS_AGENT]);
const tasks = reassign<Task>([...TASKS, ...TASKS_REORG, ...ECOSYSTEMS.flatMap(ecosystemTasks), ...TASKS_V08, ...TASKS_CODE, ...TASKS_AGENT]);
const all: Item[] = [...epics, ...tasks];
const laneInfo: Record<string, Lane | undefined> = LANES;
const sizeInfo: Record<string, Size | undefined> = SIZES;
const laneOf = (item: Item): Lane => {
  const lane = laneInfo[item.lane ?? ""];
  if (!lane) throw new Error(`${item.key}: unknown lane ${item.lane}`);
  return lane;
};
const sizeOf = (item: Item): Size => {
  const size = sizeInfo[item.size ?? ""];
  if (!size) throw new Error(`${item.key}: unknown size ${item.size}`);
  return size;
};
const monthOf = (month: string) => {
  const found = MONTHS[month];
  if (!found) throw new Error(`unknown month ${month}`);
  return found;
};

// ── Validation
const errors: string[] = [];
const byKey = new Map<string, Item>();
for (const item of all) {
  if (byKey.has(item.key)) errors.push(`duplicate key ${item.key}`);
  byKey.set(item.key, item);
}
for (const task of tasks) {
  if (!byKey.has(task.epic) || byKey.get(task.epic)?.kind !== "epic") errors.push(`${task.key}: unknown epic ${task.epic}`);
  for (const dep of task.deps ?? []) if (!byKey.has(dep)) errors.push(`${task.key}: unknown dependency ${dep}`);
  if (!laneInfo[task.lane]) errors.push(`${task.key}: unknown lane ${task.lane}`);
  if (!sizeInfo[task.size]) errors.push(`${task.key}: size must be XS, S, or M`);
  if (!MONTHS[task.month]) errors.push(`${task.key}: unknown month ${task.month}`);
}
const mapped = all.filter((i) => i.key.startsWith("#")).map((i) => Number(i.key.slice(1)));
for (const n of OPEN_ISSUES) if (!mapped.includes(n)) errors.push(`open issue #${n} is not mapped`);
for (const n of mapped) if (!OPEN_ISSUES.includes(n)) errors.push(`#${n} is mapped but not an open issue`);
if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}

// ── Labels
function labelsFor(item: Item): string[] {
  const set = new Set(["roadmap", ...(item.areas ?? [])]);
  if (item.eco) set.add(ecosystemLabel(item.eco).name);
  if (item.kind === "epic") {
    set.add("type: epic");
  } else {
    set.add(laneOf(item).label);
    set.add(sizeOf(item).label);
    for (const type of item.types ?? []) set.add(type);
    if (item.goodFirst) set.add("good first issue");
    if (item.helpWanted || item.goodFirst) set.add("help wanted");
    if (item.blocked) set.add("status: blocked");
  }
  return [...set];
}

const ecoIds = new Set(all.flatMap((i) => (i.eco ? [i.eco] : [])));
const labelDefs = [...LABELS, ...[...ecoIds].sort().map(ecosystemLabel)];
const known = new Set([...EXISTING_LABELS, ...labelDefs.map((l) => l.name)]);
for (const item of all) for (const l of labelsFor(item)) if (!known.has(l)) errors.push(`${item.key}: undefined label ${l}`);
if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}

// ── Bodies. `{{ref:key}}` is resolved to an issue number by apply.mjs.
const ref = (key: string) => `{{ref:${key}}}`;
const marker = (key: string) => `<!-- offing-roadmap-key: ${key} -->`;
const monthLine = (m: string) => `${monthOf(m).title} (${monthOf(m).window})`;

function taskBody(task: Task): string {
  const lines: string[] = [
    marker(task.key),
    `> **Epic:** ${ref(task.epic)} · **Phase:** ${monthLine(task.month)}`,
    `> **Lane:** \`${laneOf(task).label}\` — ${laneOf(task).who} · **Size:** ${task.size} (${sizeOf(task).meaning})`,
    "",
  ];
  if (task.blocked) lines.push(`> [!WARNING]\n> **Blocked:** ${task.blocked}`, "");
  lines.push("## Goal", task.goal, "");
  lines.push("## Agent brief", "", "**Files**", ...task.files.map((f) => `- \`${f}\``), "");
  lines.push("**Steps**", ...task.steps.map((s, i) => `${i + 1}. ${s}`), "");
  const dont = task.dont ?? [
    "Do not expand scope beyond this issue; open a follow-up instead.",
    "Do not add network access to scans.",
  ];
  lines.push("**Do not**", ...dont.map((d) => `- ${d}`), "");
  if (task.lane !== "maintainer") lines.push("**Run**", "```bash", "npm ci", "npm run check", "```", "");
  lines.push("## Done when", ...task.done.map((d) => `- [ ] ${d}`), "");
  if (task.deps?.length) lines.push("## Depends on", ...task.deps.map((d) => `- ${ref(d)}`), "");
  lines.push(
    "---",
    "<sub>Part of the Offing H1 roadmap. New here? Read `CONTRIBUTING.md` and `AGENTS.md`, then comment to claim this issue. One issue = one pull request.</sub>",
  );
  return lines.join("\n");
}

function epicBody(epic: Epic, children: Task[]): string {
  const lines: string[] = [
    marker(epic.key),
    `> **Epic** · **Phase:** ${monthLine(epic.month)}${epic.tier ? ` · **Tier:** ${epic.tier}${epic.tier === 2 ? " (community-led; may slip without blocking v1)" : ""}` : ""}`,
    "",
    "## Outcome",
    epic.goal,
    "",
  ];
  if (epic.scope?.length) lines.push("## Scope", ...epic.scope.map((s) => `- ${s}`), "");
  if (epic.nonGoals?.length) lines.push("## Non-goals", ...epic.nonGoals.map((s) => `- ${s}`), "");
  lines.push("## Tasks", ...children.map((c) => `- [ ] ${ref(c.key)}`), "");
  if (epic.exit?.length) lines.push("## Exit criteria", ...epic.exit.map((s) => `- [ ] ${s}`), "");
  lines.push("---", "<sub>Pick any open task above whose dependencies are closed. Lane labels say who it suits.</sub>");
  return lines.join("\n");
}

const issues = all.map((item) => {
  const children = tasks.filter((t) => t.epic === item.key);
  return {
    key: item.key,
    existing: item.key.startsWith("#") ? Number(item.key.slice(1)) : null,
    kind: item.kind ?? "task",
    title: item.title,
    month: item.month,
    phase: monthOf(item.month).title,
    lane: item.lane ?? null,
    size: item.size ?? null,
    epic: item.epic ?? null,
    deps: item.deps ?? [],
    labels: labelsFor(item),
    body: item.kind === "epic" ? epicBody(item as Epic, children) : taskBody(item as Task),
  };
});

// ── Output
mkdirSync(outDir, { recursive: true });
writeFileSync(join(outDir, "issues.json"), JSON.stringify({ program: MILESTONE, phases: Object.entries(MONTHS).map(([month, m]) => ({ month, title: m.title, dueOn: m.dueOn, description: phaseDescription(month) })), issues }, null, 2) + "\n");
writeFileSync(join(outDir, "labels.json"), JSON.stringify(labelDefs, null, 2) + "\n");

const count = (pred: (i: (typeof issues)[number]) => boolean) => issues.filter(pred).length;
const months = Object.keys(MONTHS);
const lanes = Object.keys(LANES);
const stats = [
  "| Month | Epics | Tasks | strong | free | maintainer | good first issue |",
  "|---|---|---|---|---|---|---|",
  ...months.map((m) => `| ${m} | ${count((i) => i.month === m && i.kind === "epic")} | ${count((i) => i.month === m && i.kind === "task")} | ${lanes.map((l) => count((i) => i.month === m && i.lane === l)).join(" | ")} | ${count((i) => i.month === m && i.labels.includes("good first issue"))} |`),
  `| **All** | **${count((i) => i.kind === "epic")}** | **${count((i) => i.kind === "task")}** | ${lanes.map((l) => `**${count((i) => i.lane === l)}**`).join(" | ")} | **${count((i) => i.labels.includes("good first issue"))}** |`,
];

const title = (key: string) => byKey.get(key)?.title ?? key;
const preview = [
  `# ${MILESTONE.title} — issue preview`,
  "",
  `Generated locally by \`planning/roadmap/build.ts\`. Nothing has been sent to GitHub.`,
  "",
  `- Issues: **${issues.length}** (${count((i) => i.existing !== null)} existing rewritten, ${count((i) => i.existing === null)} new)`,
  `- Labels to ensure: **${labelDefs.length}**`,
  `- Milestones: ${Object.values(MONTHS).map((m) => m.title).join("; ")}`,
  "",
  ...stats,
  "",
  ...months.flatMap((m) => [
    `## ${monthOf(m).title} (${monthOf(m).window})`,
    "",
    ...epics.filter((e) => e.month === m).flatMap((e) => {
      const children = tasks.filter((t) => t.epic === e.key);
      return [
        `### ${e.key.startsWith("#") ? `${e.key} ` : ""}${e.title} (${children.length} tasks)`,
        "",
        "| Key | Task | Month | Lane | Size | Labels |",
        "|---|---|---|---|---|---|",
        ...children.map((c) => `| \`${c.key}\` | ${c.title} | ${c.month} | ${c.lane} | ${c.size} | ${(issues.find((i) => i.key === c.key)?.labels ?? []).filter((l) => l === "good first issue" || l.startsWith("eco:") || l.startsWith("status:")).join(", ")} |`),
        "",
      ];
    }),
  ]),
  "## Sample bodies",
  "",
  ...["E-guardrail", "guard.cli", "go.parse-1", "#43"].flatMap((k) => [`### ${title(k)}`, "", "```markdown", issues.find((i) => i.key === k)?.body ?? "", "```", ""]),
].join("\n");
writeFileSync(join(outDir, "preview.md"), preview + "\n");

console.log(`OK: ${issues.length} issues (${count((i) => i.kind === "epic")} epics, ${count((i) => i.kind === "task")} tasks), ${labelDefs.length} labels`);
console.log(stats.join("\n"));
