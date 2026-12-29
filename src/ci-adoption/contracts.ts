import type { WorkflowEdit } from "./files.js";

export type InstallationMode = "observe" | "protect" | "enforce";
export type InstallationChoice = InstallationMode | "remove";

export interface SharedWorkflow {
  readonly repository: string;
  readonly commit: string;
  readonly path: string;
}

export type InstallationPlan =
  | { readonly status: "ready"; readonly edit: WorkflowEdit }
  | { readonly status: "unchanged" | "review" | "unsupported"; readonly reason: string };

export function installationChoice(value: string | undefined): InstallationChoice | undefined {
  switch (value) {
    case "observe":
    case "protect":
    case "enforce":
    case "remove":
      return value;
    default:
      return undefined;
  }
}
