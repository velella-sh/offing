import type { LifecycleScan } from "@velella/ebb/domain";
import { buildForecast } from "@velella/ebb/forecast";
import type { Forecast, ForecastEvent } from "@velella/ebb/forecast";
import { parsePurl, purlIdentity } from "@velella/ebb/purl";
import type { RegistryV2Rule } from "@velella/ebb/registry";

import type { SourceLocation, UnclassifiedReference } from "./domain.js";
import { forecastBuckets, predictionText } from "./forecast-timeline.js";
import type { ForecastBucket } from "./forecast-timeline.js";
import { forecastVersion } from "./forecast-version.js";
import type { ForecastPrediction } from "./predicted/forecast.js";

export interface RepositoryForecast extends Forecast {
  /** Events by horizon, the grouping the terminal report prints. */
  buckets: ForecastBucket[];
  noData: UnclassifiedReference[];
  predictions?: ForecastPrediction[];
}

export function buildForecastReport(
  scan: LifecycleScan,
  rules: readonly RegistryV2Rule[],
  today: string,
  months: number,
  noData: UnclassifiedReference[],
  predictions: readonly ForecastPrediction[] = [],
): RepositoryForecast {
  const findings = scan.findings.map((finding) => {
    const version = forecastVersion(finding);
    return version === undefined ? finding : { ...finding, version };
  });
  const { groups, affecting, total, ...head } = buildForecast({ ...scan, findings }, rules, today, months);
  // The buckets come before the month groups: they are the short answer the groups spell out.
  const inWindow = predictions.filter(({ date }) => date >= today && date <= head.until);
  const buckets = forecastBuckets({ ...head, groups, affecting, total }, inWindow);
  return {
    ...head,
    buckets,
    groups,
    affecting,
    total,
    noData,
    ...(inWindow.length === 0 ? {} : { predictions: inWindow }),
  };
}

export function forecastWeather(events: readonly ForecastEvent[], hasNoData: boolean): "clear" | "cloudy" | "storm" {
  if (events.some(({ severity }) => severity === "high" || severity === "critical")) return "storm";
  return events.length > 0 || hasNoData ? "cloudy" : "clear";
}

/** Keep each data value on one terminal line, even when a repository supplies control characters. */
export function singleLine(text: string): string {
  return text.replace(
    /\p{Cc}|\p{Zl}|\p{Zp}/gu,
    (character) => `\\u${character.charCodeAt(0).toString(16).padStart(4, "0")}`,
  );
}

export function locationText({ path, line }: SourceLocation): string {
  return line === undefined ? singleLine(path) : `${singleLine(path)}:${line}`;
}

const EBB_NEW_PRODUCT_FORM = "https://github.com/velella-sh/ebb/issues/new";

/** Product name and PURL for a no-data entry; some detectors put the PURL in `component`. */
function ebbProduct({ component, reference }: UnclassifiedReference): { name: string; purl?: string } {
  const candidate = component.startsWith("pkg:") ? component : reference.startsWith("pkg:") ? reference : undefined;
  if (candidate === undefined) return { name: component };
  try {
    const parsed = parsePurl(candidate);
    const name = parsed.namespace === undefined ? parsed.name : `${parsed.namespace}/${parsed.name}`;
    return { name, purl: purlIdentity(parsed) };
  } catch {
    return { name: component };
  }
}

/** Prefilled Ebb new-product form link for one component with no lifecycle rule. */
function ebbRequestUrl(entry: UnclassifiedReference): string {
  const { name, purl } = ebbProduct(entry);
  const query = new URLSearchParams({
    template: "new-product.yml",
    title: `data: add ${name}`,
  });
  if (purl !== undefined) query.set("purl", purl);
  return `${EBB_NEW_PRODUCT_FORM}?${query.toString()}`;
}

/** Render the affected events by horizon with the original locations and explicit data gaps. */
export function renderForecastText(forecast: RepositoryForecast): string {
  const lines = [
    `Weather: ${forecastWeather(forecast.buckets[0]?.events ?? [], forecast.noData.length > 0)}`,
    `Forecast from ${forecast.today} to ${forecast.until} (${forecast.months} month${forecast.months === 1 ? "" : "s"})`,
  ];

  for (const bucket of forecast.buckets) {
    lines.push(
      "",
      bucket.label,
      `  ${bucket.affecting} affecting this repository, ${bucket.total - bucket.affecting} elsewhere`,
    );
    for (const event of bucket.events) {
      lines.push(`  ${event.date}  ${singleLine(event.title)} [${event.severity}] (${singleLine(event.ruleId)})`);
      for (const finding of event.findings) lines.push(`    ${locationText(finding)}`);
    }
    for (const prediction of bucket.predictions ?? []) lines.push(`  ${predictionText(prediction)}`);
  }

  if (forecast.noData.length > 0) {
    lines.push("", "No data");
    for (const entry of forecast.noData) {
      const { component, reference, reason, location } = entry;
      lines.push(
        `  ${singleLine(component)} (${singleLine(reference)}) at ${locationText(location)}: ${singleLine(reason)}`,
        `    Request a rule in Ebb: ${ebbRequestUrl(entry)}`,
      );
    }
  }
  return lines.join("\n");
}
