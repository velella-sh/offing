import { compareFindings } from "../diff.js";
import type { Finding } from "../domain.js";

export function comparePatchFindings(
  before: readonly Finding[],
  after: readonly Finding[],
  moved: ReadonlyMap<string, string>,
) {
  const originals = new Map<Finding, Finding>();
  const normalized = before.map((finding) => {
    const path = moved.get(finding.location.path);
    if (!path) return finding;
    const renamed = { ...finding, location: { ...finding.location, path } };
    originals.set(renamed, finding);
    return renamed;
  });
  const result = compareFindings(normalized, after);
  return { ...result, fixed: result.fixed.map((finding) => originals.get(finding) ?? finding) };
}
