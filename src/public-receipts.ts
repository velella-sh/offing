import type { VerifyResult } from "./verify-result.js";

/** A published verification result: `url` serves exactly the `result` document to anyone. */
export interface PublicReceipt {
  url: string;
  result: VerifyResult;
}

/**
 * The reviewed public receipts behind migration success rates. Add an entry only through a pull request, with an
 * https URL a reader can open. The rules are in docs/spec/merge-confidence/v1.md. Empty until receipts are published.
 */
export const PUBLIC_RECEIPTS: readonly PublicReceipt[] = [];
