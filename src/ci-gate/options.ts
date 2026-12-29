import { severityValues, type Severity } from "../domain.js";
import { expiredPolicies, type ExpiredPolicy } from "../baseline.js";
import { lifecycleGateRules, parseFailWithin } from "../policy.js";
import type { CiGatePolicy } from "./contracts.js";

export function gateMode(input: string | undefined): CiGatePolicy["mode"] {
  if (!input) return "protect";
  if (input === "observe" || input === "protect" || input === "enforce") return input;
  throw new Error("CI mode must be observe, protect or enforce.");
}

export function gateThreshold(input: string | undefined): Severity | "none" | undefined {
  if (!input || input === "none") return input === "none" ? input : undefined;
  const value = severityValues.find((severity) => severity === input);
  if (!value) throw new Error("Invalid CI severity threshold.");
  return value;
}

function numberOption(input: string, label: string, max: number): number {
  if (!/^\d+$/.test(input) || Number(input) > max) throw new Error(`${label} must be a whole number from 0 to ${max}.`);
  return Number(input);
}

export function baselineOptions(warn: string | undefined, expired: string | undefined) {
  const onExpired: ExpiredPolicy | undefined = expiredPolicies.find((policy) => policy === expired);
  if (expired && !onExpired) throw new Error("Expired baseline behavior must be resurface or fail.");
  const warnWithinDays = warn === undefined ? undefined : numberOption(warn, "Baseline warning days", 365);
  return { ...(onExpired ? { onExpired } : {}), ...(warnWithinDays === undefined ? {} : { warnWithinDays }) };
}

export function ciHistoryDepth(depth: string | undefined): number | undefined {
  return depth === undefined ? undefined : numberOption(depth, "History depth", 100);
}

export function ciLifecycleRules(ended: boolean, within: string | undefined) {
  const days = within === undefined ? undefined : parseFailWithin(within);
  if (within !== undefined && days === undefined)
    throw new Error("Fail-within must be a whole number of days from 0 to 3650.");
  return lifecycleGateRules(ended, days);
}
