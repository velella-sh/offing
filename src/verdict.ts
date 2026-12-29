import { checkRange, createEbb, type EbbInstance } from "@velella/ebb";
import type { RegistryV2Rule } from "@velella/ebb/registry";

const instances = new WeakMap<RegistryV2Rule, EbbInstance>();

function instanceFor(rule: RegistryV2Rule): EbbInstance {
  let instance = instances.get(rule);
  if (!instance) {
    // Ebb's `check` skips usage-only rules; the detector has already chosen this rule, so only its range is asked.
    const component = { ...rule };
    delete component.usage;
    delete component.usageScope;
    delete component["x-usage"];
    instance = createEbb({ ecosystems: [[component]] });
    instances.set(rule, instance);
  }
  return instance;
}

/**
 * Ebb's verdict on whether `version` falls under `rule`. Asks about this rule alone, so a detector's own
 * narrowing (ID prefix, event, deadline) still decides which rules are candidates.
 * @throws for an unreadable version or rule range.
 */
export function ruleCovers(rule: RegistryV2Rule, version: string): boolean {
  return instanceFor(rule).check(rule.purl, version).matches.length > 0;
}

/**
 * Ebb's verdict on whether `rule` applies to any version in a VERS range.
 * shortcut: `checkRange` reads only the active data, so a rule that is not in it never overlaps; ask a
 * single-rule instance once Ebb's `createEbb` offers `checkRange`.
 */
export function ruleOverlaps(rule: RegistryV2Rule, range: string): boolean {
  return checkRange(rule.purl, range).matches.some((match) => match.ruleId === rule.id);
}
