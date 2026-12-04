import { isComponentImpactRule } from "../../lifecycle-event.js";
import { loadDataFile } from "../../ebb-data.js";
import { parsePurl } from "@velella/ebb/purl";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { PythonRule } from "./types.js";

export async function loadRules(): Promise<readonly PythonRule[]> {
  const registry = validateRegistryV2(await loadDataFile("registry/python.json"));
  return registry.rules
    .filter((rule) => isComponentImpactRule(rule) && !rule.usage?.some(({ kind }) => kind === "symbol"))
    .flatMap<PythonRule>((rule) => {
      const { type, name } = parsePurl(rule.purl);
      if (type === "pypi") return [{ ...rule, kind: "package", package: name }];
      const hints = rule["x-python"];
      if (hints?.kind !== "runtime" || typeof hints.maximumVersion !== "string") return [];
      return [
        {
          ...rule,
          kind: "runtime",
          maximumVersion: hints.maximumVersion,
          scheduled: hints.scheduled === true,
        },
      ];
    });
}
