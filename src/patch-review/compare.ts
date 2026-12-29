import { compareFindings } from "../diff.js";
import type { Finding } from "../domain.js";

export function comparePatchFindings(
  before: readonly Finding[],
  after: readonly Finding[],
  moved: ReadonlyMap<string, string>,
) {
  const originals = new Map<Finding, Finding>();
  const normalized = before.map((finding) => {
    const from = finding.location.path;
    const path = moved.get(from);
    const usages = finding.usages?.map((usage) => {
      const to = moved.get(usage.location.path);
      return to ? { ...usage, location: { ...usage.location, path: to } } : usage;
    });
    if (!path && !usages?.some((usage, index) => usage !== finding.usages?.[index])) return finding;
    const renamed = {
      ...finding,
      // Summaries name their file, and the fingerprint covers the summary.
      ...(path ? { summary: finding.summary.replaceAll(from, path), location: { ...finding.location, path } } : {}),
      ...(usages ? { usages } : {}),
    };
    originals.set(renamed, finding);
    return renamed;
  });
  const result = compareFindings(normalized, after);
  return { ...result, fixed: result.fixed.map((finding) => originals.get(finding) ?? finding) };
}
