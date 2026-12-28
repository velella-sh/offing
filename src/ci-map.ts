import type { JobDeadline } from "./domain.js";

const GROUPS = [
  { state: "broken", label: "Broken", mark: "X" },
  { state: "dated", label: "Dated", mark: "!" },
  { state: "undated", label: "Undated", mark: "?" },
] as const;

const AXIS = 24;

const day = (date: string): number => Date.parse(`${date}T00:00:00Z`);

/** Where a date sits between today and the latest date on the map, from 0 (today or past) to 1. */
function position(date: string, today: string, jobs: readonly JobDeadline[]): number {
  const end = Math.max(...jobs.map((job) => (job.date ? day(job.date) : 0)));
  const span = end - day(today);
  return span > 0 ? Math.min(1, Math.max(0, (day(date) - day(today)) / span)) : 0;
}

/** The job map as plain ASCII: one row per job on a shared time axis, then its reason and source. */
export function ciMapText(jobs: readonly JobDeadline[], today: string): string[] {
  const names = jobs.map((job) => `${job.path} > ${job.job}`);
  const width = Math.max(...names.map((name) => name.length));
  const lines = [
    `CI job map (today ${today})`,
    "X broken now, ! breaks on the date, ? no end date. The axis runs from today to the latest date.",
  ];
  for (const { state, label, mark } of GROUPS) {
    const group = jobs.filter((job) => job.state === state);
    if (group.length === 0) continue;
    lines.push("", `${label} (${group.length})`);
    for (const job of group) {
      const at = job.date ? Math.round(position(job.date, today, jobs) * (AXIS - 1)) : -1;
      const axis = at < 0 ? " ".repeat(AXIS) : `${"-".repeat(at)}${mark}${"-".repeat(AXIS - 1 - at)}`;
      const name = `${job.path} > ${job.job}`.padEnd(width);
      lines.push(`  ${mark} ${(job.date ?? "no date").padEnd(10)}  |${axis}|  ${name}`.trimEnd());
      const matrix = job.cause?.matrix ? ` (matrix: ${job.cause.matrix})` : "";
      const where = job.cause ? ` (line ${job.cause.line})` : "";
      lines.push(`      ${job.reason}${matrix}${where}`);
      if (job.source) lines.push(`      Source: ${job.source}`);
    }
  }
  return lines;
}

export const CI_MAP_STYLE = `
section.ci-map{margin:0 0 1.5rem}section.ci-map .scroll{overflow-x:auto}
section.ci-map table{border-collapse:collapse;width:100%}
section.ci-map th,section.ci-map td{border-bottom:1px solid #8886;padding:.3rem .5rem;text-align:left;vertical-align:top}
section.ci-map summary{cursor:pointer;font-weight:600;margin:.5rem 0}
section.ci-map .axis{position:relative;display:block;width:10rem;height:1.2rem;border-inline:1px solid}
section.ci-map .axis b{position:absolute;transform:translateX(-50%)}
@media print{section.ci-map tr{break-inside:avoid}}`;

/** The same map as tables, one per state. The state and date are words in cells; the axis only repeats them. */
export function ciMapHtml(jobs: readonly JobDeadline[], today: string, escape: (value: string) => string): string {
  const sections = GROUPS.flatMap(({ state, label, mark }) => {
    const group = jobs.filter((job) => job.state === state);
    if (group.length === 0) return [];
    const rows = group.map((job) => {
      const axis = job.date
        ? `<span class="axis" aria-hidden="true"><b style="left:${(position(job.date, today, jobs) * 100).toFixed(1)}%">${mark}</b></span>`
        : "";
      const matrix = job.cause?.matrix ? ` (matrix: ${job.cause.matrix})` : "";
      const source = job.source?.startsWith("https://") ? ` <a href="${escape(job.source)}">Source</a>` : "";
      return [
        `<tr><th scope="row">${escape(job.job)}<br><small>${escape(job.path)}:${job.line}</small></th>`,
        `<td>${mark} ${label}</td><td>${escape(job.date ?? "no date")}</td><td>${axis}</td>`,
        `<td>${escape(job.reason + matrix)}${source}</td></tr>`,
      ].join("");
    });
    return [
      // Undated jobs need no action, so they start closed to keep a large map short.
      `<details${state === "undated" ? "" : " open"}><summary>${label} (${group.length})</summary><div class="scroll"><table>`,
      '<thead><tr><th scope="col">Job</th><th scope="col">State</th><th scope="col">Date</th><th scope="col">Timeline</th><th scope="col">Reason</th></tr></thead>',
      `<tbody>${rows.join("\n")}</tbody></table></div></details>`,
    ];
  });
  return [
    '<section class="ci-map">',
    "<h2>CI job map</h2>",
    `<p class="meta">The timeline runs from today (${escape(today)}) to the latest date.</p>`,
    ...sections,
    "</section>",
  ].join("\n");
}
