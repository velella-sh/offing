import type { EventRefs } from "./context.js";

export function gitlabRefs(env: NodeJS.ProcessEnv): EventRefs {
  const provider = "gitlab";
  const head = env.CI_COMMIT_SHA;
  if (env.CI_PIPELINE_SOURCE === "push") {
    return { provider, head, event: "push", base: env.CI_COMMIT_BEFORE_SHA };
  }
  if (env.CI_PIPELINE_SOURCE === "merge_request_event") {
    switch (env.CI_MERGE_REQUEST_EVENT_TYPE) {
      case "detached":
        return { provider, head, event: "merge-request", base: env.CI_MERGE_REQUEST_DIFF_BASE_SHA };
      case "merged_result":
        return {
          provider,
          head,
          event: "merged-result",
          base: env.CI_MERGE_REQUEST_PIPELINE_BASE_SHA || env.CI_MERGE_REQUEST_TARGET_BRANCH_SHA,
        };
      case "merge_train":
        // Use the target branch SHA to report the whole train, including earlier requests.
        return { provider, head, event: "merge-train", base: env.CI_MERGE_REQUEST_TARGET_BRANCH_SHA };
    }
  }
  return { provider, event: "unsupported", base: undefined, head };
}
