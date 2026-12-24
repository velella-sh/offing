import type { McpServer } from "@modelcontextprotocol/server";
import * as z from "zod/v4";

import type { OffingAgentTools } from "../../agent-tools.js";
import { productionDrift } from "../../drift/production.js";
import { failure, registerMcpTool, repositoryInput, success } from "../tool-support.js";

export function registerProductionDrift(server: McpServer, tools: OffingAgentTools): void {
  registerMcpTool(server, tools, {
    name: "production_drift",
    title: "Compare the code with production",
    description:
      "Call before you say an upgrade is done, when you have a local cloud or cluster export (aws lambda list-functions, aws eks describe-cluster, kubectl get -o json). Reads only local files and returns offing.production-drift.v1: per service, the version the repository states, the version running, the gap, and unknown with a reason when the two cannot be paired.",
    inputSchema: z.object({
      ...repositoryInput,
      inventory_paths: z.array(z.string().min(1)).min(1).max(16).describe("Paths to local inventory export files."),
    }),
    async handler(_context, { repository_path, inventory_paths }) {
      try {
        return success(await productionDrift(repository_path, inventory_paths));
      } catch (error) {
        return failure(error);
      }
    },
  });
}
