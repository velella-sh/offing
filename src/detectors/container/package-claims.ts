/**
 * Package lifecycles that differ from their distribution (RHEL Application Streams, Alpine repositories, Debian and
 * Ubuntu exceptions), read from the support claims Ebb ships with its distribution registry. Dates stay in Ebb.
 */
import type { validateRegistryV2 } from "@velella/ebb/registry";

import { withPaidSupport, type PaidSupport } from "../../paid-support.js";
import type { DetectorFinding } from "../../sdk.js";
import { ruleCovers } from "../../verdict.js";

export type SupportClaim = NonNullable<ReturnType<typeof validateRegistryV2>["supportContext"]>["claims"][number];

/** What the repository states about an installed package. A fact left out matches any claim. */
export interface PackageFacts {
  purl: string;
  version: string;
  distribution: string;
  release: string;
  architecture?: string;
  stream?: string;
}

const ARCHITECTURES: Readonly<Record<string, string>> = {
  amd64: "x86_64",
  arm64: "aarch64",
};
const NEUTRAL = new Set(["all", "noarch"]);

const architecture = (value: string): string => ARCHITECTURES[value] ?? value;

function architectureDiffers(claimed: string | undefined, installed: string | undefined): boolean {
  if (!claimed || !installed || NEUTRAL.has(installed)) return false;
  return architecture(claimed) !== architecture(installed);
}

function applies(claim: SupportClaim, facts: PackageFacts): boolean {
  if (claim.purl !== facts.purl || claim.withdrawnOn !== undefined) return false;
  const scope = claim.scope ?? {};
  if (scope.distribution !== facts.distribution || scope.release !== facts.release) return false;
  if (scope.stream && facts.stream && scope.stream !== facts.stream) return false;
  if (scope.build && scope.build !== facts.version) return false;
  if (architectureDiffers(scope.architecture, facts.architecture)) return false;
  try {
    return ruleCovers(claim, facts.version);
  } catch {
    return false;
  }
}

const latest = (claims: readonly SupportClaim[]): string | undefined =>
  claims
    .flatMap(({ effectiveTo }) => (effectiveTo ? [effectiveTo] : []))
    .sort()
    .at(-1);

function paidSupport(claims: readonly SupportClaim[]): PaidSupport[] {
  return claims.flatMap(({ layer, status, scope, effectiveTo }) =>
    (layer === "managed-service" || layer === "commercial") && status === "supported" && scope?.provider && effectiveTo
      ? [
          {
            provider: scope.provider,
            ...(scope.plan ? { plan: scope.plan } : {}),
            distribution: scope.distribution ?? "",
            release: scope.release ?? "",
            until: effectiveTo,
          },
        ]
      : [],
  );
}

/**
 * The verdict for one package: `undefined` when Ebb makes no claim about it, `null` when it is supported with no
 * end date, and otherwise the finding, without its location.
 */
export function packageClaimVerdict(
  claims: readonly SupportClaim[],
  facts: PackageFacts,
): Omit<DetectorFinding, "id" | "location"> | null | undefined {
  const matching = claims.filter((claim) => applies(claim, facts)).sort((a, b) => a.id.localeCompare(b.id));
  const distribution = matching.filter(({ layer }) => layer === "distribution");
  const ended = distribution.filter(({ status }) => status !== "supported");
  const deciding = ended.length > 0 ? ended : distribution;
  const [first] = deciding;
  if (!first) return undefined;
  const deadline =
    ended
      .flatMap(({ effectiveFrom }) => (effectiveFrom ? [effectiveFrom] : []))
      .sort()
      .at(0) ?? latest(distribution.filter(({ status }) => status === "supported"));
  if (ended.length === 0 && deadline === undefined) return null;
  const { repository, stream } = first.scope ?? {};
  const where = [
    `${facts.distribution} ${facts.release}`,
    ...(repository ? [`${repository} repository`] : []),
    ...(facts.distribution === "redhat" && stream ? [`Application Stream ${stream}`] : []),
  ].join(", ");
  const name = facts.purl.slice(facts.purl.lastIndexOf("/") + 1);
  const state =
    deadline === undefined ? "is not supported" : `${ended.length > 0 ? "lost" : "has"} support until ${deadline}`;
  const conditions = [...new Set(deciding.flatMap((claim) => claim.conditions ?? []))];
  const finding: Omit<DetectorFinding, "id" | "location"> = {
    ruleId: first.id,
    title: `${name} has its own support dates on ${facts.distribution} ${facts.release}`,
    summary: [`${name} (${where}) ${state}.`, ...conditions].join(" "),
    severity: ended.length > 0 && deadline === undefined ? "high" : "low",
    ...(deadline === undefined ? {} : { deadline }),
    sources: deciding.flatMap((claim) => claim.sources),
  };
  return withPaidSupport(finding, {
    dated: true,
    options: paidSupport(matching),
  });
}
