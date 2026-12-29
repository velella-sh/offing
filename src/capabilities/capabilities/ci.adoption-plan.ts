import type { Capability } from "../schema.js";

const ciAdoptionPlan: Capability = {
  id: "ci.adoption-plan",
  status: "supported",
  version: "1",
  description: "Inventory GitHub CI installations and stage a pinned rollout across local authorized checkouts.",
  ecosystems: ["github-actions"],
};

export default ciAdoptionPlan;
