import type { EventRefs } from "./context.js";

function property(value: unknown, key: string): unknown {
  return typeof value === "object" && value !== null && Object.hasOwn(value, key) ? Reflect.get(value, key) : undefined;
}

function sha(value: unknown, key: string): string | undefined {
  const ref = property(value, key);
  return typeof ref === "string" ? ref : undefined;
}

export function githubRefs(name: string | undefined, payload: unknown): EventRefs {
  const provider = "github";
  switch (name) {
    case "pull_request":
    case "pull_request_target": {
      const pr = property(payload, "pull_request");
      const base = property(pr, "base");
      const head = property(pr, "head");
      const baseName = property(property(base, "repo"), "full_name");
      const headName = property(property(head, "repo"), "full_name");
      const fork = headName !== undefined && baseName !== undefined && headName !== baseName;
      return {
        provider,
        event: fork ? "fork-pull-request" : "pull-request",
        base: sha(base, "sha"),
        head: sha(head, "sha"),
      };
    }
    case "merge_group": {
      const group = property(payload, "merge_group");
      return { provider, event: "merge-group", base: sha(group, "base_sha"), head: sha(group, "head_sha") };
    }
    case "push":
      return {
        provider,
        event: "push",
        base: sha(payload, "before"),
        head: sha(payload, "after"),
        forced: property(payload, "forced") === true,
        deleted: property(payload, "deleted") === true,
      };
    default:
      return { provider, event: "unsupported", base: undefined, head: undefined };
  }
}
