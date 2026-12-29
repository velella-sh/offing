import type { WorkflowEdit } from "../ci-adoption/files.js";

export interface ProposalEvidence {
  readonly rule: string;
  readonly severity: string;
  readonly path: string;
  readonly line: number;
  readonly source: string;
}

export interface AdoptionProvenance {
  readonly base: string;
  readonly engineVersion: string;
  readonly ebbDataVersion: string | null;
}

export type AdoptionDecision =
  | { readonly status: "ready"; readonly base: string; readonly edits: readonly WorkflowEdit[] }
  | { readonly status: "refused" | "review" | "no-data" | "unsupported" | "error"; readonly reason: string };

export interface AdoptionProposal {
  readonly provenance: AdoptionProvenance;
  readonly decision: AdoptionDecision;
  readonly evidence: ProposalEvidence | null;
  readonly remotePullRequests: "unknown" | "duplicate" | "clear";
}
