/** Identifies the schema a session report conforms to (`schemas/session-report.v1.schema.json`). */
export const SESSION_REPORT_SCHEMA_VERSION = "offing.session-report.v1" as const;

/** One lifecycle rule the session's checks named. */
export interface SessionRule {
  ruleId: string;
  /** Distinct changes in which the rule was rejected. */
  rejections: number;
  /** `fixed` only when a later scan of the same session passed and named this rule. */
  status: "fixed" | "remaining";
  /** The project's memory now suggests this rule as an agent instruction. */
  suggested: boolean;
}

/** One session's outcomes. It holds no path, name, source text, transcript, or token count. */
export interface SessionReport {
  schemaVersion: typeof SESSION_REPORT_SCHEMA_VERSION;
  /** A short digest of the session ID, so a shared report does not carry the host's identifier. */
  session: string;
  /** `open` means no session end was recorded, so later changes may be missing. */
  status: "no-events" | "open" | "closed";
  coverage: {
    events: number;
    duplicates: number;
    /** Changes that named no rule; they prove nothing about an earlier rejection. */
    unattributed: number;
    /** Records of this project that could not be read; they cannot be assigned to a session. */
    malformed: number;
  };
  /** Changes by outcome. */
  checks: { passed: number; rejected: number; noData: number; unsupported: number; error: number };
  counts: { preventions: number; suggestions: number; confirmedFixes: number; remaining: number };
  rules: SessionRule[];
  dataVersions: string[];
}
