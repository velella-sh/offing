import { BUNDLED_ECOSYSTEMS } from "@velella/ebb/data-bundle";
import { getActiveData } from "../ebb-data.js";
import type { ActiveData } from "@velella/ebb/data-source";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";

export async function lifecycleRules(data?: ActiveData): Promise<RegistryV2Rule[]> {
  const active = data ?? (await getActiveData());
  const registries = await Promise.all(
    BUNDLED_ECOSYSTEMS.map(async (ecosystem) => validateRegistryV2(await active.read(`registry/${ecosystem}.json`))),
  );
  return registries.flatMap((registry) => registry.rules);
}

export function lifecyclePackageRules(rules: readonly RegistryV2Rule[]): RegistryV2Rule[] {
  return rules.filter((rule) => !rule.usage?.some(({ kind }) => kind === "symbol"));
}
