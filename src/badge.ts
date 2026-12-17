import type { ScanResult, Severity } from "./domain.js";
import { severityValues } from "./domain.js";
import { required } from "./required.js";

/** Brand palette (the "dusk" identity, see brand/README.md) plus muted severity colors that sit next to it. */
const colors = {
  clean: "#6A5590",
  quiet: "#727169",
  low: "#B89B3C",
  medium: "#C9822F",
  high: "#9A3F5E",
  expired: "#6E2B44",
} as const;

const severityColors: Record<Severity, string> = {
  critical: colors.high,
  high: colors.high,
  medium: colors.medium,
  low: colors.low,
  info: colors.quiet,
};

export interface BadgeState {
  message: string;
  color: string;
}

interface BadgeScan {
  findings: readonly Pick<ScanResult["findings"][number], "severity">[];
  data?: Pick<NonNullable<ScanResult["data"]>, "stale">;
}

/**
 * What the README badge says. Counts findings after baseline comparison and names the highest
 * remaining severity; `expired` and `stale` only ever add to that, they never hide a finding.
 */
export function badgeState(result: BadgeScan, expiredFailure = false): BadgeState {
  const count = result.findings.length;
  const highest = [...severityValues]
    .reverse()
    .find((severity) => result.findings.some((finding) => finding.severity === severity));
  const stale = result.data?.stale === true;
  if (expiredFailure) return { message: highest ? `${count} ${highest} · expired` : "expired", color: colors.expired };
  if (highest) return { message: `${count} ${highest}${stale ? " · stale" : ""}`, color: severityColors[highest] };
  return stale ? { message: "stale", color: colors.quiet } : { message: "clean", color: colors.clean };
}

/** Shields.io endpoint schema v1; contains aggregate counts only, after baseline comparison. */
export function renderBadgeEndpoint(result: Pick<ScanResult, "findings" | "data">, expiredFailure = false): string {
  const { message, color } = badgeState(result, expiredFailure);
  return JSON.stringify({ schemaVersion: 1, label: "offing", message, color, labelColor: "#1F1F28" });
}

export type BadgeStyle = "flat" | "flat-square" | "for-the-badge";

export const badgeStyles: readonly BadgeStyle[] = ["flat", "flat-square", "for-the-badge"];

const LABEL = "offing";
const HEIGHT = 20;
const LARGE_HEIGHT = 28;
const PAD = 7;
const ICON = 12;
const LARGE_ICON = 16;
const GAP = 4;
const LABEL_TEXT_WIDTH = 34;
const LARGE_LABEL_TEXT_WIDTH = 40;
const GLYPH_WIDTH = 6.4;
const FONT = "Verdana,Geneva,DejaVu Sans,sans-serif";
const WHITE = "#FFFFFF";
const DARK_TEXT = "#1F1F28";

interface BadgeLayout {
  height: number;
  radius: number;
  fontSize: number;
  fontWeight: number;
  iconSize: number;
  labelTextWidth: number;
  uppercase: boolean;
}

function layoutFor(style: BadgeStyle): BadgeLayout {
  if (style === "for-the-badge") {
    return {
      height: LARGE_HEIGHT,
      radius: 0,
      fontSize: 10,
      fontWeight: 700,
      iconSize: LARGE_ICON,
      labelTextWidth: LARGE_LABEL_TEXT_WIDTH,
      uppercase: true,
    };
  }
  return {
    height: HEIGHT,
    radius: style === "flat" ? 3 : 0,
    fontSize: 11,
    fontWeight: 400,
    iconSize: ICON,
    labelTextWidth: LABEL_TEXT_WIDTH,
    uppercase: false,
  };
}

function luminance(hex: string): number {
  const linearChannel = (start: number): number => {
    const value = Number.parseInt(hex.slice(start, start + 2), 16) / 255;
    return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * linearChannel(1) + 0.7152 * linearChannel(3) + 0.0722 * linearChannel(5);
}

/** WCAG 2.1 contrast ratio between two `#RRGGBB` colors, from 1 (identical) to 21. */
export function contrastRatio(left: string, right: string): number {
  const first = luminance(left);
  const second = luminance(right);
  return (Math.max(first, second) + 0.05) / (Math.min(first, second) + 0.05);
}

/** White or the badge's near-black, whichever reads better on the message color; both clear WCAG AA. */
export function readableTextColor(background: string): string {
  return contrastRatio(background, WHITE) >= contrastRatio(background, DARK_TEXT) ? WHITE : DARK_TEXT;
}

export type BadgeSnippetFormat = "markdown" | "html" | "rst";

export const badgeSnippetFormats: readonly BadgeSnippetFormat[] = ["markdown", "html", "rst"];

export function isBadgeSnippetFormat(value: string): value is BadgeSnippetFormat {
  return (badgeSnippetFormats as readonly string[]).includes(value);
}

/** `owner/name` from a GitHub remote URL; undefined for another host or a malformed URL. */
export function repositoryFromRemote(url: string): string | undefined {
  const match = /^(?:git@|ssh:\/\/git@|https?:\/\/(?:[^@/]+@)?)github\.com[:/]([^/]+)\/(.+?)(?:\.git)?$/i.exec(
    url.trim(),
  );
  if (!match) return undefined;
  const owner = required(match[1], "repository owner");
  const name = required(match[2], "repository name").replace(/\.git$/, "");
  return name.length > 0 ? `${owner}/${name}` : undefined;
}

/** Both segments of `owner/name`; the length check narrows the split array to a pair. */
function isRepositoryPair(parts: string[]): parts is [string, string] {
  return parts.length === 2;
}

function repositoryParts(repository: string): [string, string] {
  const parts = repository.split("/");
  if (!isRepositoryPair(parts) || parts.some((part) => part.length === 0 || part === "." || part === "..")) {
    throw new Error(`Invalid repository "${repository}"; expected owner/name`);
  }
  return parts;
}

const encodeSegment = (value: string): string =>
  encodeURIComponent(value).replace(
    /[!'()*]/g,
    (character) => `%${character.charCodeAt(0).toString(16).toUpperCase()}`,
  );

function escapeHtmlAttribute(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

/**
 * README markup for the badge a repository publishes from its `offing-badge` branch. The repository name is
 * percent-encoded into the URL and HTML-escaped in the attribute, so a hostile name cannot break out of the markup.
 */
export function badgeSnippet(repository: string, format: BadgeSnippetFormat, branch = "offing-badge"): string {
  const [owner, name] = repositoryParts(repository);
  const branchPath = branch
    .split("/")
    .filter((part) => part.length > 0)
    .map(encodeSegment)
    .join("/");
  if (branchPath.length === 0) throw new Error("The badge branch must not be empty");
  const image = `https://raw.githubusercontent.com/${encodeSegment(owner)}/${encodeSegment(name)}/${branchPath}/offing-badge.svg`;
  const target = `https://github.com/${encodeSegment(owner)}/${encodeSegment(name)}`;
  if (format === "html")
    return `<a href="${escapeHtmlAttribute(target)}"><img alt="offing" src="${escapeHtmlAttribute(image)}"></a>`;
  if (format === "rst") return `.. image:: ${image}\n   :target: ${target}\n   :alt: offing`;
  return `[![offing](${image})](${target})`;
}

/** The half-sun mark (brand/glyph-night.svg) in the badge's light-on-dark color. */
function mark(x: number, y: number, size = ICON): string {
  return [
    `<g transform="translate(${x} ${y}) scale(${size / 120})" fill="#A592CC">`,
    '<path d="M30 56A30 30 0 0 1 90 56Z"/>',
    '<rect x="20" y="62" width="80" height="10" rx="1.5"/>',
    '<rect x="32" y="78" width="56" height="8" rx="1.5"/>',
    '<rect x="46" y="92" width="28" height="8" rx="1.5"/>',
    "</g>",
  ].join("");
}

/**
 * A self-contained SVG badge in the Offing brand colors. Text widths are fixed with
 * `textLength`, so the layout does not depend on which font the viewer has.
 */
export function renderBadgeSvg(result: BadgeScan, expiredFailure = false, style: BadgeStyle = "flat"): string {
  return renderStatusBadge(LABEL, badgeState(result, expiredFailure), style);
}

export function renderCampaignBadge(merged: number, total: number): string {
  return renderStatusBadge(
    "campaign",
    { message: `${merged}/${total} merged`, color: total > 0 && merged === total ? colors.clean : colors.quiet },
    "flat",
  );
}

function renderStatusBadge(name: string, { message, color }: BadgeState, style: BadgeStyle): string {
  const layout = layoutFor(style);
  const labelTextWidth = name === LABEL ? layout.labelTextWidth : Math.round(name.length * GLYPH_WIDTH);
  const labelWidth = PAD + layout.iconSize + GAP + labelTextWidth + PAD;
  const messageText = Math.round(message.length * GLYPH_WIDTH);
  const messageWidth = messageText + 2 * PAD;
  const width = labelWidth + messageWidth;
  const label = `${name}: ${message}`;
  const shownLabel = layout.uppercase ? name.toUpperCase() : name;
  const shownMessage = layout.uppercase ? message.toUpperCase() : message;
  const baseline = layout.height / 2 + 3.8;
  return [
    `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${layout.height}" viewBox="0 0 ${width} ${layout.height}" role="img" aria-label="${label}">`,
    `<title>${label}</title>`,
    `<clipPath id="r"><rect width="${width}" height="${layout.height}" rx="${layout.radius}"/></clipPath>`,
    '<g clip-path="url(#r)">',
    `<rect width="${labelWidth}" height="${layout.height}" fill="${DARK_TEXT}"/>`,
    `<rect x="${labelWidth}" width="${messageWidth}" height="${layout.height}" fill="${color}"/>`,
    "</g>",
    mark(PAD, (layout.height - layout.iconSize) / 2, layout.iconSize),
    `<g font-family="${FONT}" font-size="${layout.fontSize * 10}" font-weight="${layout.fontWeight}" text-rendering="geometricPrecision" style="font-variant-ligatures:none" transform="scale(.1)">`,
    `<text x="${(PAD + layout.iconSize + GAP) * 10}" y="${Math.round(baseline * 10)}" fill="${WHITE}" textLength="${labelTextWidth * 10}">${shownLabel}</text>`,
    `<text x="${(labelWidth + PAD) * 10}" y="${Math.round(baseline * 10)}" fill="${readableTextColor(color)}" textLength="${messageText * 10}">${shownMessage}</text>`,
    "</g>",
    "</svg>",
  ].join("");
}
