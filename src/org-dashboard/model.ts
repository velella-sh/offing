import { createHash } from "node:crypto";

import { applyFallbackOwners } from "../fleet-forecast/capture.js";
import { parseForecastRecording } from "../fleet-forecast/input.js";
import { buildFleetForecast, compareFleetForecast, type FleetForecast, horizons } from "../fleet-forecast/model.js";
import { OffingError } from "../offing-error.js";
import { type FleetResult, isFleetResult } from "../rollup.js";

const identifier = (value: string): string => createHash("sha256").update(value).digest("hex");

function refused(message: string): never {
  throw new OffingError("invalid-argument", message);
}

function repositoryRows(recording: FleetResult, forecast: FleetForecast) {
  const found = new Map(recording.byRepository.map((row) => [row.name, row]));
  const buckets = new Map(forecast.byRepository.map((group) => [group.name, group]));
  return recording.repositoryStatus.map(({ host, name, status }) => {
    const group = buckets.get(name);
    const row = found.get(name);
    const due = (months: number) => group?.buckets.find((bucket) => bucket.months === months)?.items.length ?? null;
    return {
      id: identifier(JSON.stringify([host, name])),
      repository: name,
      status,
      // A repository that was not read has no counts, so it never reads as clean.
      findings: group ? (row?.findings ?? 0) : null,
      noData: group?.coverage.noData ?? null,
      nearestDeadline: row?.nearestDeadline ?? null,
      due3: due(3),
      due6: due(6),
      due12: due(12),
    };
  });
}

function windows(forecast: FleetForecast) {
  return horizons.map((months) => {
    const items = forecast.byRepository.flatMap(
      (group) => group.buckets.find((bucket) => bucket.months === months)?.items ?? [],
    );
    return {
      id: String(months),
      months,
      findings: items.length,
      repositories: new Set(items.map((item) => item.repository)).size,
    };
  });
}

/**
 * One Fleet recording as dashboard data. Finding and deadline counts are copied from the recording, and the
 * forecast is the one `forecast --fleet` prints for it, so every number can be checked against that JSON.
 */
export function orgDashboard(recording: unknown, previous?: FleetForecast) {
  const { today, repositories } = parseForecastRecording(recording);
  if (!isFleetResult(recording)) refused("Expected the complete offing.fleet.v1 recording.");
  const { dataVersion } = recording;
  if (typeof dataVersion !== "string" || !dataVersion) {
    refused("The recording has no Ebb data version. Record it again with offing fleet <org> --json --forecast-input.");
  }
  if (previous && previous.today > today) refused("The previous forecast cannot be newer than the recording.");

  // Unowned findings get the same placeholder `forecast --fleet` gives them, which --previous requires.
  const observed = applyFallbackOwners(repositories, {});
  const forecast = buildFleetForecast(observed, today);
  if (previous) forecast.changes = compareFleetForecast(previous, forecast, observed);
  const rows = repositoryRows(recording, forecast);
  const scanned = forecast.byRepository.length;
  return {
    forecast,
    data: {
      schemaVersion: "offing.org-dashboard.v1" as const,
      today,
      dataVersion,
      summary: {
        repositories: rows.length,
        scanned,
        unavailable: rows.length - scanned,
        findings: recording.findings,
        withoutDeadlines: rows.filter((row) => row.findings !== null && row.nearestDeadline === null).length,
        new: forecast.changes?.new.length ?? null,
        closer: forecast.changes?.closer.length ?? null,
        fixed: forecast.changes?.fixed.length ?? null,
      },
      repositories: rows,
      deadlines: recording.deadlines.map(({ deadline, findings, repositories: affected }) => ({
        id: deadline,
        deadline,
        findings,
        repositories: affected.length,
      })),
      forecast: windows(forecast),
    },
  };
}
