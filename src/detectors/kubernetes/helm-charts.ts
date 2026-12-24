import type { RegistryV2Rule } from "@velella/ebb/registry";

/**
 * The identity of a Helm chart, `pkg:generic/helm-chart/<publisher>/<chart>`. Ebb names the publisher, and each of its
 * chart rules cites that publisher's `index.yaml`, so the repository URL of a chart comes from the rules themselves.
 */

const PREFIX = "pkg:generic/helm-chart/";

/** Repository URLs whose index the publisher moved to another address, which is the one the rules cite. */
const MOVED: Readonly<Record<string, string>> = {
  "charts.bitnami.com/bitnami": "repo.broadcom.com/bitnami-files",
  "stevehipwell.github.io/helm-charts": "steve.hipwell.xyz/helm-charts",
};

/** Host and path of an HTTP repository URL, lower case and without a trailing slash. */
export function repositoryAddress(repository: string): string | undefined {
  try {
    const url = new URL(repository.trim());
    if (url.protocol !== "http:" && url.protocol !== "https:") return undefined;
    return `${url.host}${url.pathname}`.replace(/\/+$/, "").toLowerCase();
  } catch {
    return undefined;
  }
}

/** Publisher name by repository address. */
export function chartPublishers(rules: readonly RegistryV2Rule[]): Map<string, string> {
  const publishers = new Map<string, string>();
  for (const rule of rules) {
    const publisher = rule.purl.startsWith(PREFIX) ? rule.purl.slice(PREFIX.length).split("/")[0] : undefined;
    if (!publisher) continue;
    for (const { url } of rule.sources) {
      const address = url.endsWith("/index.yaml") ? repositoryAddress(url.slice(0, -"/index.yaml".length)) : undefined;
      if (address) publishers.set(address, publisher);
    }
  }
  return publishers;
}

export function chartPurl(
  repository: string,
  name: string,
  publishers: ReadonlyMap<string, string>,
): string | undefined {
  const address = repositoryAddress(repository);
  const publisher = address === undefined ? undefined : publishers.get(MOVED[address] ?? address);
  return publisher === undefined ? undefined : `${PREFIX}${publisher}/${name}`;
}

const CHART_VERSION = /^v?(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)(?:\+[0-9A-Za-z.-]+)?$/;

/** The semantic version of a literal pin, or undefined for a range or no version. */
export function chartVersion(version: string | undefined): string | undefined {
  return CHART_VERSION.exec(version ?? "")?.[1];
}
