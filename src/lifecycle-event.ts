import { isSourceUsageRule, type LifecycleEvent, type RegistryV2Rule } from "@velella/ebb/registry";

export type ReportLifecycleEvent = Exclude<LifecycleEvent, "end-of-active-support" | "end-of-extended-support">;

/** A support-phase milestone alone does not say the component is out of support. */
export function isSupportPhaseMilestone(event: LifecycleEvent): boolean {
  return event === "end-of-active-support" || event === "end-of-extended-support";
}

export function isComponentImpactRule(rule: RegistryV2Rule): boolean {
  return !isSupportPhaseMilestone(rule.event) && !isSourceUsageRule(rule);
}

/** Preserve the published report categories when Ebb names a more specific support phase. */
export function reportLifecycleEvent(event: LifecycleEvent): ReportLifecycleEvent {
  return event === "end-of-active-support" || event === "end-of-extended-support" ? "end-of-support" : event;
}
