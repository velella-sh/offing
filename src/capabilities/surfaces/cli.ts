import type { CapabilitySurface } from "../schema.js";
import { VERSION } from "../../version.js";

const cli: CapabilitySurface = {
  id: "cli",
  kind: "cli",
  status: "supported",
  version: VERSION,
  entryPoints: ["offing"],
  capabilityIds: [
    "repository.scan",
    "deprecation.list",
    "deprecation.explain",
    "migration.context.create",
    "migration.execute",
    "environment.doctor",
    "snippet.check",
    "version.recommend",
    "ci.adoption-plan",
  ],
};

export default cli;
