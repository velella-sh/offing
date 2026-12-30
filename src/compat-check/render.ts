// The incompatibility section of the text and HTML reports. It is information: it never changes an exit code.

import type { Incompatibility } from "../domain.js";
import { t } from "../i18n.js";

function side({ purl, version, location }: Incompatibility["subject"]): string {
  const at = location.line === undefined ? location.path : `${location.path}:${location.line}`;
  return `${decodeURIComponent(purl.replace(/^pkg:(?:generic\/|[a-z]+\/)/, ""))} ${version} (${at})`;
}

export function incompatibilityTextLines(entries: readonly Incompatibility[] | undefined): string[] {
  if (!entries?.length) return [];
  return [
    "",
    t("Incompatible versions (informational): {count}", {
      count: entries.length,
    }),
    ...entries.flatMap((entry) => [
      `  ${side(entry.subject)} × ${side(entry.requires)}`,
      `    ${t("Constraint: {value}", { value: entry.constraint })}`,
      `    ${t("Source: {url}", { url: entry.source.url })}`,
    ]),
  ];
}

export function incompatibilityHtml(
  entries: readonly Incompatibility[] | undefined,
  escape: (value: string) => string,
): string[] {
  if (!entries?.length) return [];
  const items = entries.map((entry) => {
    const source = /^https:\/\//i.test(entry.source.url)
      ? `<a href="${escape(entry.source.url)}" rel="noopener noreferrer">${escape(entry.source.title)}</a>`
      : escape(`${entry.source.title} ${entry.source.url}`);
    return `<li>${escape(side(entry.subject))} × ${escape(side(entry.requires))}: <code>${escape(entry.constraint)}</code> ${source}</li>`;
  });
  return [`<section><h2>Incompatible versions (informational)</h2><ul>${items.join("")}</ul></section>`];
}
