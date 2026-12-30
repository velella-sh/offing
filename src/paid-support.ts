// The `support` key of `.offing.json`: purchased or extended support the user declares, as Ebb's SupportContext.
import type { Finding } from "./domain.js";

export interface SupportDeclaration {
  provider: string;
  plan?: string;
  distribution?: string;
  release?: string;
  entitlement: "active" | "inactive" | "unknown";
}

/** One paid coverage Ebb offers for a finding, which counts only when declared. */
export interface PaidSupport {
  provider: string;
  plan?: string;
  distribution: string;
  release: string;
  until: string;
}

export interface SupportEvidence {
  /** The deadline alone decides the severity, so it is set again on every scan. */
  dated: boolean;
  options: PaidSupport[];
}

/** How the detector cache holds the evidence; it is removed before the finding is reported. */
type Carrier = { offingSupport?: SupportEvidence };

const evidence = new WeakMap<object, SupportEvidence>();

export function withPaidSupport<T extends object>(finding: T, support: SupportEvidence): T {
  evidence.set(finding, support);
  return finding;
}

/** Writes the evidence onto the engine's attributed finding for cache serialization. */
export function cachePaidSupport<T extends object>(finding: T, detection: object): T & Carrier {
  const support = evidence.get(detection);
  return support === undefined ? finding : { ...finding, offingSupport: support };
}

/** Moves the private evidence off a finding, so no output carries it. */
export function withoutPaidSupport(finding: Finding): Finding {
  const carried: Finding & Carrier = finding;
  if (carried.offingSupport === undefined) return finding;
  const { offingSupport, ...result } = carried;
  evidence.set(result, offingSupport);
  return result;
}

function declared(option: PaidSupport, declaration: SupportDeclaration): boolean {
  return (
    declaration.entitlement === "active" &&
    declaration.provider === option.provider &&
    (declaration.plan === undefined || declaration.plan === option.plan) &&
    (declaration.distribution === undefined || declaration.distribution === option.distribution) &&
    (declaration.release === undefined || declaration.release === option.release)
  );
}

export const supportName = ({ provider, plan }: { provider: string; plan?: string }): string =>
  plan ? `${provider} ${plan}` : provider;

/** Applies the declared support. It runs after detection, so a configuration change never meets a cached result. */
export function applyPaidSupport(
  findings: readonly Finding[],
  declarations: readonly SupportDeclaration[],
  today: string,
): Finding[] {
  return findings.map((finding) => {
    const support = evidence.get(finding);
    if (!support) return finding;
    const best = support.options
      .filter((option) => declarations.some((declaration) => declared(option, declaration)))
      .sort((left, right) => left.until.localeCompare(right.until))
      .at(-1);
    if (best && best.until > (finding.deadline ?? "")) {
      const { provider, plan, until } = best;
      return {
        ...finding,
        severity: until <= today ? "high" : "low",
        deadline: until,
        support: { provider, ...(plan ? { plan } : {}) },
        summary: `${finding.summary} This result relies on ${supportName(best)} support until ${until}.`,
      };
    }
    const due = support.dated && finding.deadline !== undefined && finding.deadline <= today;
    return due ? { ...finding, severity: "high" } : finding;
  });
}
