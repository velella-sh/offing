export type CiProvider = "generic" | "github" | "gitlab";
export type CiEvent =
  | "explicit"
  | "pull-request"
  | "fork-pull-request"
  | "merge-group"
  | "merge-request"
  | "merged-result"
  | "merge-train"
  | "push"
  | "unsupported";

export interface EventRefs {
  provider: CiProvider;
  event: CiEvent;
  base: string | undefined;
  head: string | undefined;
  forced?: boolean;
  deleted?: boolean;
}

export interface RefOptions {
  base?: string | undefined;
  head?: string | undefined;
  fullScan?: boolean | undefined;
  historyDepth?: number | undefined;
}
