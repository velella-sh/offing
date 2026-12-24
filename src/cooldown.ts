// The `cooldown` key of `.offing.json`: a release is a target only once Ebb dates it at least that many days back.
import { addDays } from "@velella/ebb/forecast";

import { loadConfig } from "./config.js";
import { runtimeSchedule } from "./runtime-lines.js";

/** The configured days, or 0 when the repository sets no cooldown. */
export async function cooldownDays(root: string): Promise<number> {
  return (await loadConfig(root))?.cooldown ?? 0;
}

/** Why `label`, released on `released`, may not be selected on `day`; undefined when it may. */
export function cooldownReason(
  label: string,
  released: string | undefined,
  day: string,
  days: number,
): string | undefined {
  if (days === 0) return undefined;
  if (released === undefined)
    return `${label} is not selected: Ebb records no release date for it (cooldown: ${days} days).`;
  return addDays(released, days) > day
    ? `${label} is not selected: it was released on ${released}, less than ${days} days before ${day} (cooldown).`
    : undefined;
}

/** Ebb dates Node.js and Python release lines only, so a patch release or another runtime has no date. */
export async function lineReleaseDate(runtime: string, version: string, day: string): Promise<string | undefined> {
  const key = runtime === "node" || runtime === "nodejs" ? "node" : runtime === "python" ? "python" : undefined;
  if (key === undefined) return undefined;
  const line = version.replace(/^v/i, "");
  return (await runtimeSchedule(key, day)).lines.find((entry) => entry.line === line)?.start;
}

/** Why a target Ebb never dates, such as a Java release or an image tag, may not be selected in `root`. */
export async function undatedReason(root: string, label: string): Promise<string | undefined> {
  return cooldownReason(label, undefined, "", await cooldownDays(root));
}

/** Why a version Offing cannot date, because a package manager or a replacement range picks it, is held back. */
export async function unpickedReason(root: string, label: string): Promise<string | undefined> {
  const days = await cooldownDays(root);
  return days === 0
    ? undefined
    : `${label} is not selected: Offing cannot check its release date (cooldown: ${days} days).`;
}

/** The sentence a fix pull request carries when a cooldown applies to it. */
export function cooldownNote(days: number, day: string): string {
  return `Cooldown: every version this change selects has an Ebb release date at least ${days} days before ${day}.`;
}
