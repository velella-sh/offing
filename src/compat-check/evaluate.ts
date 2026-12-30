// Applies the Ebb compatibility tables to the version facts. Ebb decides; a result is reported only when both sides
// were found in the repository and a sourced row rejects the pair. `unknown` is never reported.

import { supports } from "@velella/ebb/compat";

import type { Incompatibility, IncompatibilityDomain } from "../domain.js";
import { evaluateGpu } from "../infra-compat/gpu.js";
import { evaluateKubernetes } from "../infra-compat/kubernetes.js";
import {
  collectVersionFacts,
  incompatibility,
  nearest,
  openRepository,
  versionsOf,
  type VersionFact,
} from "./facts.js";

function domainOf(purl: string): IncompatibilityDomain {
  if (purl.startsWith("pkg:npm/")) return "javascript";
  if (purl.startsWith("pkg:pypi/")) return "python";
  if (purl.startsWith("pkg:bioconductor/") || purl === "pkg:generic/bioconductor") return "bioconductor";
  if (/\/(?:postgresql|mysql-connector-j)$/.test(purl)) return "database-driver";
  return "build-tool";
}

/** One pair, rejected only when every version both facts stand for is rejected. */
function rejection(subject: VersionFact, runtime: VersionFact) {
  let row;
  for (const version of versionsOf(subject)) {
    for (const runtimeVersion of versionsOf(runtime)) {
      const result = supports(subject.purl, version, runtime.purl, runtimeVersion);
      if (result.status !== "not-supported") return undefined;
      row = result.row;
    }
  }
  return row;
}

export function evaluateFacts(facts: readonly VersionFact[]): Incompatibility[] {
  const byPurl = new Map<string, VersionFact[]>();
  for (const entry of facts) byPurl.set(entry.purl, [...(byPurl.get(entry.purl) ?? []), entry]);
  const found: Incompatibility[] = [];
  for (const subject of facts) {
    // The GPU tables answer through their own query, in `infra-compat/gpu.ts`.
    if (/^pkg:(?:pypi\/(?:torch|tensorflow(?:-gpu)?)|generic\/nvidia\/.*)$/.test(subject.purl)) continue;
    for (const [purl, candidates] of byPurl) {
      if (purl === subject.purl) continue;
      for (const runtime of nearest(subject, candidates)) {
        const row = rejection(subject, runtime);
        const vers = row?.requires.find((requirement) => requirement.purl === purl)?.vers;
        if (!row || vers === undefined) continue;
        found.push(incompatibility(domainOf(subject.purl), subject, runtime, vers, row.source));
      }
    }
  }
  return found;
}

function key({ domain, subject, requires }: Incompatibility): string {
  const at = ({ purl, location }: Incompatibility["subject"]) => `${location.path}:${location.line}:${purl}`;
  return `${domain} ${at(subject)} ${at(requires)}`;
}

/** Every incompatibility the repository at `root` states, in a stable order. */
export async function findIncompatibilities(
  root: string,
  ignored: (path: string) => boolean = () => false,
): Promise<Incompatibility[]> {
  const repository = await openRepository(root, ignored);
  const facts = await collectVersionFacts(repository, ignored);
  const found = [
    ...evaluateFacts(facts),
    ...(await evaluateKubernetes(repository)),
    ...(await evaluateGpu(repository, facts)),
  ];
  return [...new Map(found.map((entry) => [key(entry), entry])).values()].sort((left, right) =>
    key(left).localeCompare(key(right), "en"),
  );
}
