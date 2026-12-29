export interface RolloutEdit {
  readonly path: string;
  readonly before: string | null;
  readonly after: string | null;
}

export interface ProposalRequest {
  readonly repository: string;
  readonly base: string;
  readonly installation: "direct" | "shared" | "divergent" | "absent";
  readonly template?: {
    readonly repository: string;
    readonly path: string;
    readonly commit: string;
  };
}

export type RepositoryProposal =
  | { readonly status: "ready"; readonly base: string; readonly edits: readonly RolloutEdit[] }
  | { readonly status: "refused" | "review" | "no-data" | "unsupported" | "error"; readonly reason: string };

export type ProposeRepository = (request: ProposalRequest) => Promise<RepositoryProposal>;

export type PlannedRepository = Omit<ProposalRequest, "installation"> & { readonly proposal: RepositoryProposal };

export interface RolloutWave {
  readonly number: number;
  readonly repositories: readonly PlannedRepository[];
}

export interface RolloutStopConditions {
  readonly maxFailures: number;
}

export type WaveResult =
  | { readonly status: "ready" }
  | {
      readonly status: "stopped";
      readonly reason: "stale-base" | "failure-limit";
      readonly repositories: readonly string[];
    };
